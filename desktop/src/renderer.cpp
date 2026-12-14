#include "renderer.hpp"
#define GL_GLEXT_PROTOTYPES
#include <GL/gl.h>
#include <ft2build.h>
#include FT_FREETYPE_H
#include <fontconfig/fontconfig.h>
#include <algorithm>
#include <cmath>
#include <cstring>

static const char* VS = R"(#version 330 core
layout(location=0) in vec2 aPos;
layout(location=1) in vec2 aUV;
layout(location=2) in vec4 aCol;
layout(location=3) in float aTex;
uniform vec2 uScreen;
out vec2 vUV; out vec4 vCol; out float vTex;
void main() {
    vec2 ndc = (aPos / uScreen) * 2.0 - 1.0;
    gl_Position = vec4(ndc.x, -ndc.y, 0.0, 1.0);
    vUV = aUV; vCol = aCol; vTex = aTex;
})";

static const char* FS = R"(#version 330 core
in vec2 vUV; in vec4 vCol; in float vTex;
uniform sampler2D uAtlas;
out vec4 FragColor;
void main() {
    if (vTex > 0.5) {
        float a = pow(texture(uAtlas, vUV).r, 0.85);
        FragColor = vec4(vCol.rgb, vCol.a * a);
    } else {
        FragColor = vCol;
    }
})";

static std::string resolve_mono_font() {
    if (FcInit()) {
        FcPattern* pat = FcNameParse((const FcChar8*)"monospace");
        FcConfigSubstitute(nullptr, pat, FcMatchPattern);
        FcDefaultSubstitute(pat);
        FcResult res;
        if (FcPattern* m = FcFontMatch(nullptr, pat, &res)) {
            FcChar8* f = nullptr;
            if (FcPatternGetString(m, FC_FILE, 0, &f) == FcResultMatch && f) {
                std::string p((const char*)f);
                FcPatternDestroy(m); FcPatternDestroy(pat);
                return p;
            }
            FcPatternDestroy(m);
        }
        FcPatternDestroy(pat);
    }
    return "/usr/share/fonts/TTF/DejaVuSansMono.ttf";
}

bool GpuRenderer::init(int win_w, int win_h, int font_px) {
    w_ = win_w; h_ = win_h;
    auto sh = [](GLenum t, const char* s) {
        GLuint id = glCreateShader(t);
        glShaderSource(id, 1, &s, nullptr);
        glCompileShader(id);
        return id;
    };
    GLuint vs = sh(GL_VERTEX_SHADER, VS), fs = sh(GL_FRAGMENT_SHADER, FS);
    prog_ = glCreateProgram();
    glAttachShader(prog_, vs); glAttachShader(prog_, fs);
    glLinkProgram(prog_);
    glDeleteShader(vs); glDeleteShader(fs);

    glGenVertexArrays(1, &vao_); glGenBuffers(1, &vbo_);
    glBindVertexArray(vao_); glBindBuffer(GL_ARRAY_BUFFER, vbo_);
    glVertexAttribPointer(0, 2, GL_FLOAT, GL_FALSE, sizeof(Vtx), (void*)offsetof(Vtx, x)); glEnableVertexAttribArray(0);
    glVertexAttribPointer(1, 2, GL_FLOAT, GL_FALSE, sizeof(Vtx), (void*)offsetof(Vtx, u)); glEnableVertexAttribArray(1);
    glVertexAttribPointer(2, 4, GL_FLOAT, GL_FALSE, sizeof(Vtx), (void*)offsetof(Vtx, r)); glEnableVertexAttribArray(2);
    glVertexAttribPointer(3, 1, GL_FLOAT, GL_FALSE, sizeof(Vtx), (void*)offsetof(Vtx, tex)); glEnableVertexAttribArray(3);

    FT_Library ft;
    if (FT_Init_FreeType(&ft) != 0) return false;
    FT_Face face;
    if (FT_New_Face(ft, resolve_mono_font().c_str(), 0, &face) != 0) return false;
    FT_Set_Pixel_Sizes(face, 0, font_px);

    const int AW = 1024, AH = 1024;
    std::vector<uint8_t> pix(AW * AH, 0);
    int px = 4, py = 4, rh = 0;

    for (int c = 32; c < 127; ++c) {
        if (FT_Load_Char(face, c, FT_LOAD_RENDER | FT_LOAD_TARGET_NORMAL) != 0) continue;
        auto& g = face->glyph;
        if (px + (int)g->bitmap.width + 4 >= AW) { px = 4; py += rh + 4; rh = 0; }
        for (unsigned int y = 0; y < g->bitmap.rows; ++y)
            std::memcpy(&pix[(py + y) * AW + px], &g->bitmap.buffer[y * g->bitmap.pitch], g->bitmap.width);
        glyphs_[c] = {
            (float)px / AW, (float)py / AH,
            (float)(px + g->bitmap.width) / AW, (float)(py + g->bitmap.rows) / AH,
            (int)g->bitmap.width, (int)g->bitmap.rows,
            g->bitmap_left, g->bitmap_top, (int)(g->advance.x >> 6)
        };
        px += g->bitmap.width + 4;
        rh = std::max(rh, (int)g->bitmap.rows);
    }
    cw_ = (float)glyphs_['M'].adv;
    lh_ = std::floor((float)(face->size->metrics.height >> 6) * 1.25f);

    glGenTextures(1, &atlas_);
    glBindTexture(GL_TEXTURE_2D, atlas_);
    glPixelStorei(GL_UNPACK_ALIGNMENT, 1);
    glTexImage2D(GL_TEXTURE_2D, 0, GL_RED, AW, AH, 0, GL_RED, GL_UNSIGNED_BYTE, pix.data());
    glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MIN_FILTER, GL_LINEAR);
    glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MAG_FILTER, GL_LINEAR);

    FT_Done_Face(face); FT_Done_FreeType(ft);
    glEnable(GL_BLEND);
    glBlendFunc(GL_SRC_ALPHA, GL_ONE_MINUS_SRC_ALPHA);
    return true;
}

void GpuRenderer::shutdown() {
    glDeleteTextures(1, &atlas_); glDeleteBuffers(1, &vbo_);
    glDeleteVertexArrays(1, &vao_); glDeleteProgram(prog_);
}

void GpuRenderer::begin_frame(int win_w, int win_h, Color4 c) {
    w_ = win_w; h_ = win_h; batch_.clear();
    glViewport(0, 0, win_w, win_h);
    glClearColor(c.r, c.g, c.b, c.a);
    glClear(GL_COLOR_BUFFER_BIT);
}

void GpuRenderer::quad(float x, float y, float w, float h, float u0, float v0, float u1, float v1, Color4 c, float tex) {
    batch_.push_back({x, y, u0, v0, c.r, c.g, c.b, c.a, tex});
    batch_.push_back({x + w, y, u1, v0, c.r, c.g, c.b, c.a, tex});
    batch_.push_back({x + w, y + h, u1, v1, c.r, c.g, c.b, c.a, tex});
    batch_.push_back({x, y, u0, v0, c.r, c.g, c.b, c.a, tex});
    batch_.push_back({x + w, y + h, u1, v1, c.r, c.g, c.b, c.a, tex});
    batch_.push_back({x, y + h, u0, v1, c.r, c.g, c.b, c.a, tex});
}

void GpuRenderer::rect(float x, float y, float w, float h, Color4 col) { quad(x, y, w, h, 0, 0, 0, 0, col, 0.0f); }
void GpuRenderer::border(float x, float y, float w, float h, float t, Color4 col) {
    rect(x, y, w, t, col); rect(x, y + h - t, w, t, col);
    rect(x, y, t, h, col); rect(x + w - t, y, t, h, col);
}

float GpuRenderer::text(float x, float y, const std::string& s, Color4 col) {
    float cx = std::floor(x), base = std::floor(y + lh_ * 0.75f);
    for (unsigned char ch : s) {
        if (ch < 32 || ch >= 127) { cx += cw_; continue; }
        const auto& g = glyphs_[ch];
        quad(std::floor(cx + g.bx), std::floor(base - g.by), (float)g.w, (float)g.h, g.u0, g.v0, g.u1, g.v1, col, 1.0f);
        cx += (float)g.adv;
    }
    return cx - x;
}

static Color4 tok_col(uint8_t k) {
    switch (k) {
        case 1: return Zed::VIOLET;
        case 2: return Zed::AMBER;
        case 3: return Zed::GREEN;
        case 4: return Zed::AMBER;
        case 5: return Zed::TEXT_DIM;
        case 6: return Zed::BLUE;
        case 7: return Zed::CYAN;
        default: return Zed::TEXT_MAIN;
    }
}

float GpuRenderer::code_text(float x, float y, const std::string& s, const uint8_t* kinds, size_t len) {
    float cx = std::floor(x), base = std::floor(y + lh_ * 0.75f);
    for (size_t i = 0; i < s.size(); ++i) {
        unsigned char ch = (unsigned char)s[i];
        if (ch < 32 || ch >= 127) { cx += cw_; continue; }
        const auto& g = glyphs_[ch];
        Color4 c = (i < len) ? tok_col(kinds[i]) : Zed::TEXT_MAIN;
        quad(std::floor(cx + g.bx), std::floor(base - g.by), (float)g.w, (float)g.h, g.u0, g.v0, g.u1, g.v1, c, 1.0f);
        cx += (float)g.adv;
    }
    return cx - x;
}

void GpuRenderer::flush() {
    if (batch_.empty()) return;
    glUseProgram(prog_);
    glUniform2f(glGetUniformLocation(prog_, "uScreen"), (float)w_, (float)h_);
    glActiveTexture(GL_TEXTURE0); glBindTexture(GL_TEXTURE_2D, atlas_);
    glBindVertexArray(vao_); glBindBuffer(GL_ARRAY_BUFFER, vbo_);
    glBufferData(GL_ARRAY_BUFFER, batch_.size() * sizeof(Vtx), batch_.data(), GL_STREAM_DRAW);
    glDrawArrays(GL_TRIANGLES, 0, (GLsizei)batch_.size());
}
