#include "renderer.hpp"
#define GL_GLEXT_PROTOTYPES
#include <GL/gl.h>
#include <ft2build.h>
#include FT_FREETYPE_H
#include <fontconfig/fontconfig.h>
#include <algorithm>
#include <cstring>

static const char* VS_SRC = R"(#version 330 core
layout(location = 0) in vec2 aPos;
layout(location = 1) in vec2 aUV;
layout(location = 2) in vec4 aCol;
layout(location = 3) in float aIsText;
uniform vec2 uScreen;
out vec2 vUV;
out vec4 vCol;
out float vIsText;
void main() {
    vec2 ndc = (aPos / uScreen) * 2.0 - 1.0;
    gl_Position = vec4(ndc.x, -ndc.y, 0.0, 1.0);
    vUV = aUV;
    vCol = aCol;
    vIsText = aIsText;
})";

static const char* FS_SRC = R"(#version 330 core
in vec2 vUV;
in vec4 vCol;
in float vIsText;
uniform sampler2D uAtlas;
out vec4 FragColor;
void main() {
    if (vIsText > 0.5) {
        float alpha = texture(uAtlas, vUV).r;
        FragColor = vec4(vCol.rgb, vCol.a * alpha);
    } else {
        FragColor = vCol;
    }
})";

static std::string find_monospace_font() {
    if (FcInit()) {
        FcPattern* pat = FcNameParse((const FcChar8*)"monospace");
        FcConfigSubstitute(nullptr, pat, FcMatchPattern);
        FcDefaultSubstitute(pat);
        FcResult res;
        if (FcPattern* match = FcFontMatch(nullptr, pat, &res)) {
            FcChar8* file = nullptr;
            if (FcPatternGetString(match, FC_FILE, 0, &file) == FcResultMatch && file) {
                std::string path((const char*)file);
                FcPatternDestroy(match);
                FcPatternDestroy(pat);
                return path;
            }
            FcPatternDestroy(match);
        }
        FcPatternDestroy(pat);
    }
    return "/usr/share/fonts/TTF/DejaVuSansMono.ttf";
}

bool GpuRenderer::init(int win_w, int win_h, int font_px) {
    win_w_ = win_w;
    win_h_ = win_h;

    auto compile = [](GLenum type, const char* src) {
        GLuint s = glCreateShader(type);
        glShaderSource(s, 1, &src, nullptr);
        glCompileShader(s);
        return s;
    };
    GLuint vs = compile(GL_VERTEX_SHADER, VS_SRC);
    GLuint fs = compile(GL_FRAGMENT_SHADER, FS_SRC);
    shader_ = glCreateProgram();
    glAttachShader(shader_, vs);
    glAttachShader(shader_, fs);
    glLinkProgram(shader_);
    glDeleteShader(vs);
    glDeleteShader(fs);

    glGenVertexArrays(1, &vao_);
    glGenBuffers(1, &vbo_);
    glBindVertexArray(vao_);
    glBindBuffer(GL_ARRAY_BUFFER, vbo_);
    glVertexAttribPointer(0, 2, GL_FLOAT, GL_FALSE, sizeof(Vertex), (void*)offsetof(Vertex, x));
    glEnableVertexAttribArray(0);
    glVertexAttribPointer(1, 2, GL_FLOAT, GL_FALSE, sizeof(Vertex), (void*)offsetof(Vertex, u));
    glEnableVertexAttribArray(1);
    glVertexAttribPointer(2, 4, GL_FLOAT, GL_FALSE, sizeof(Vertex), (void*)offsetof(Vertex, r));
    glEnableVertexAttribArray(2);
    glVertexAttribPointer(3, 1, GL_FLOAT, GL_FALSE, sizeof(Vertex), (void*)offsetof(Vertex, is_text));
    glEnableVertexAttribArray(3);

    FT_Library ft;
    if (FT_Init_FreeType(&ft) != 0) return false;
    FT_Face face;
    std::string font_path = find_monospace_font();
    if (FT_New_Face(ft, font_path.c_str(), 0, &face) != 0) return false;
    FT_Set_Pixel_Sizes(face, 0, font_px);

    const int ATLAS_W = 512, ATLAS_H = 512;
    std::vector<uint8_t> pixels(ATLAS_W * ATLAS_H, 0);
    int pen_x = 2, pen_y = 2, row_h = 0;

    for (int c = 32; c < 127; ++c) {
        if (FT_Load_Char(face, c, FT_LOAD_RENDER) != 0) continue;
        auto& g = face->glyph;
        if (pen_x + (int)g->bitmap.width + 2 >= ATLAS_W) {
            pen_x = 2;
            pen_y += row_h + 2;
            row_h = 0;
        }
        for (unsigned int y = 0; y < g->bitmap.rows; ++y) {
            std::memcpy(&pixels[(pen_y + y) * ATLAS_W + pen_x],
                        &g->bitmap.buffer[y * g->bitmap.pitch],
                        g->bitmap.width);
        }
        glyphs_[c] = {
            (float)pen_x / ATLAS_W, (float)pen_y / ATLAS_H,
            (float)(pen_x + g->bitmap.width) / ATLAS_W, (float)(pen_y + g->bitmap.rows) / ATLAS_H,
            (int)g->bitmap.width, (int)g->bitmap.rows,
            g->bitmap_left, g->bitmap_top,
            (int)(g->advance.x >> 6)
        };
        pen_x += g->bitmap.width + 2;
        row_h = std::max(row_h, (int)g->bitmap.rows);
    }
    cell_w_ = (float)glyphs_['M'].advance;
    line_h_ = (float)(face->size->metrics.height >> 6) + 4.0f;

    glGenTextures(1, &atlas_tex_);
    glBindTexture(GL_TEXTURE_2D, atlas_tex_);
    glPixelStorei(GL_UNPACK_ALIGNMENT, 1);
    glTexImage2D(GL_TEXTURE_2D, 0, GL_RED, ATLAS_W, ATLAS_H, 0, GL_RED, GL_UNSIGNED_BYTE, pixels.data());
    glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MIN_FILTER, GL_NEAREST);
    glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MAG_FILTER, GL_NEAREST);

    FT_Done_Face(face);
    FT_Done_FreeType(ft);

    glEnable(GL_BLEND);
    glBlendFunc(GL_SRC_ALPHA, GL_ONE_MINUS_SRC_ALPHA);
    return true;
}

void GpuRenderer::shutdown() {
    glDeleteTextures(1, &atlas_tex_);
    glDeleteBuffers(1, &vbo_);
    glDeleteVertexArrays(1, &vao_);
    glDeleteProgram(shader_);
}

void GpuRenderer::begin_frame(int win_w, int win_h, Color4 clear_col) {
    win_w_ = win_w;
    win_h_ = win_h;
    batch_.clear();
    glViewport(0, 0, win_w, win_h);
    glClearColor(clear_col.r, clear_col.g, clear_col.b, clear_col.a);
    glClear(GL_COLOR_BUFFER_BIT);
}

void GpuRenderer::push_quad(float x, float y, float w, float h, float u0, float v0, float u1, float v1, Color4 c, float is_text) {
    batch_.push_back({x, y, u0, v0, c.r, c.g, c.b, c.a, is_text});
    batch_.push_back({x + w, y, u1, v0, c.r, c.g, c.b, c.a, is_text});
    batch_.push_back({x + w, y + h, u1, v1, c.r, c.g, c.b, c.a, is_text});
    batch_.push_back({x, y, u0, v0, c.r, c.g, c.b, c.a, is_text});
    batch_.push_back({x + w, y + h, u1, v1, c.r, c.g, c.b, c.a, is_text});
    batch_.push_back({x, y + h, u0, v1, c.r, c.g, c.b, c.a, is_text});
}

void GpuRenderer::draw_rect(float x, float y, float w, float h, Color4 col) {
    push_quad(x, y, w, h, 0, 0, 0, 0, col, 0.0f);
}

void GpuRenderer::draw_border(float x, float y, float w, float h, float t, Color4 col) {
    draw_rect(x, y, w, t, col);
    draw_rect(x, y + h - t, w, t, col);
    draw_rect(x, y, t, h, col);
    draw_rect(x + w - t, y, t, h, col);
}

float GpuRenderer::draw_text(float x, float y, const std::string& text, Color4 col) {
    float cx = x;
    float baseline = std::floor(y + line_h_ * 0.76f);
    for (unsigned char ch : text) {
        if (ch < 32 || ch >= 127) { cx += cell_w_; continue; }
        const auto& g = glyphs_[ch];
        push_quad(std::floor(cx + g.bearing_x), std::floor(baseline - g.bearing_y), (float)g.width, (float)g.height,
                  g.u0, g.v0, g.u1, g.v1, col, 1.0f);
        cx += (float)g.advance;
    }
    return cx - x;
}

static Color4 token_palette(uint8_t kind) {
    switch (kind) {
        case 1: return {0.38f, 0.65f, 0.98f, 1.0f}; // Keyword
        case 2: return {0.20f, 0.83f, 0.60f, 1.0f}; // Type
        case 3: return {0.98f, 0.75f, 0.14f, 1.0f}; // String
        case 4: return {0.96f, 0.45f, 0.71f, 1.0f}; // Number
        case 5: return {0.42f, 0.45f, 0.50f, 1.0f}; // Comment
        case 6: return {0.65f, 0.55f, 0.98f, 1.0f}; // Function
        case 7: return {0.58f, 0.64f, 0.72f, 1.0f}; // Operator
        default: return {0.89f, 0.91f, 0.94f, 1.0f};
    }
}

float GpuRenderer::draw_highlighted_text(float x, float y, const std::string& text, const uint8_t* kinds, size_t len) {
    float cx = x;
    float baseline = std::floor(y + line_h_ * 0.76f);
    for (size_t i = 0; i < text.size(); ++i) {
        unsigned char ch = (unsigned char)text[i];
        if (ch < 32 || ch >= 127) { cx += cell_w_; continue; }
        const auto& g = glyphs_[ch];
        Color4 c = (i < len) ? token_palette(kinds[i]) : token_palette(0);
        push_quad(std::floor(cx + g.bearing_x), std::floor(baseline - g.bearing_y), (float)g.width, (float)g.height,
                  g.u0, g.v0, g.u1, g.v1, c, 1.0f);
        cx += (float)g.advance;
    }
    return cx - x;
}

void GpuRenderer::flush() {
    if (batch_.empty()) return;
    glUseProgram(shader_);
    glUniform2f(glGetUniformLocation(shader_, "uScreen"), (float)win_w_, (float)win_h_);
    glActiveTexture(GL_TEXTURE0);
    glBindTexture(GL_TEXTURE_2D, atlas_tex_);
    glBindVertexArray(vao_);
    glBindBuffer(GL_ARRAY_BUFFER, vbo_);
    glBufferData(GL_ARRAY_BUFFER, batch_.size() * sizeof(Vertex), batch_.data(), GL_STREAM_DRAW);
    glDrawArrays(GL_TRIANGLES, 0, (GLsizei)batch_.size());
}
