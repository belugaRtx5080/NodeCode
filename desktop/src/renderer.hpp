#pragma once
#include "theme.hpp"
#include <cstdint>
#include <string>
#include <vector>

struct Glyph {
    float u0, v0, u1, v1;
    int w, h, bx, by, adv;
};

class GpuRenderer {
public:
    bool init(int win_w, int win_h, int font_px);
    void shutdown();
    void begin_frame(int win_w, int win_h, Color4 clear_col);
    void rect(float x, float y, float w, float h, Color4 col);
    void border(float x, float y, float w, float h, float t, Color4 col);
    float text(float x, float y, const std::string& s, Color4 col);
    float code_text(float x, float y, const std::string& s, const uint8_t* kinds, size_t len);
    void flush();

    float cw() const { return cw_; }
    float lh() const { return lh_; }

private:
    struct Vtx { float x, y, u, v, r, g, b, a, tex; };
    unsigned int vao_ = 0, vbo_ = 0, prog_ = 0, atlas_ = 0;
    int w_ = 1440, h_ = 900;
    float cw_ = 11.0f, lh_ = 24.0f;
    Glyph glyphs_[128]{};
    std::vector<Vtx> batch_;
    void quad(float x, float y, float w, float h, float u0, float v0, float u1, float v1, Color4 c, float tex);
};
