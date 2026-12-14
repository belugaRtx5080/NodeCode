#pragma once
#include <cstdint>
#include <string>
#include <vector>

struct Color4 {
    float r, g, b, a;
};

struct GlyphInfo {
    float u0, v0, u1, v1;
    int width, height;
    int bearing_x, bearing_y;
    int advance;
};

class GpuRenderer {
public:
    bool init(int win_w, int win_h, int font_px = 18);
    void shutdown();
    void begin_frame(int win_w, int win_h, Color4 clear_col);
    void draw_rect(float x, float y, float w, float h, Color4 col);
    void draw_border(float x, float y, float w, float h, float thick, Color4 col);
    float draw_text(float x, float y, const std::string& text, Color4 col);
    float draw_highlighted_text(float x, float y, const std::string& text, const uint8_t* kinds, size_t len);
    void flush();

    float cell_width() const { return cell_w_; }
    float line_height() const { return line_h_; }

private:
    struct Vertex {
        float x, y, u, v;
        float r, g, b, a;
        float is_text;
    };

    unsigned int vao_ = 0, vbo_ = 0, shader_ = 0, atlas_tex_ = 0;
    int win_w_ = 1280, win_h_ = 800;
    float cell_w_ = 10.0f, line_h_ = 22.0f;
    GlyphInfo glyphs_[128]{};
    std::vector<Vertex> batch_;

    void push_quad(float x, float y, float w, float h, float u0, float v0, float u1, float v1, Color4 c, float is_text);
};
