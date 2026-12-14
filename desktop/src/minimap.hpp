#pragma once
#include "renderer.hpp"
#include "theme.hpp"
#include "workspace.hpp"
#include <algorithm>
#include <cmath>

inline Color4 mini_token_color(uint8_t k) {
    switch (k) {
        case 1: return {0.776f, 0.471f, 0.867f, 0.80f}; // Keyword
        case 2: return {0.898f, 0.753f, 0.482f, 0.80f}; // Type
        case 3: return {0.596f, 0.765f, 0.475f, 0.80f}; // String
        case 6: return {0.380f, 0.686f, 0.937f, 0.80f}; // Function
        default: return {0.435f, 0.467f, 0.522f, 0.60f};
    }
}

inline void render_minimap(GpuRenderer& r, Workspace& ws, float x, float y, float w, float h, size_t vis_rows) {
    using namespace Zed;
    ws.minimap_rect = {x, y, w, h};
    r.rect(x, y, w, h, BG_SIDEBAR);
    r.rect(x, y, 1.0f, h, BORDER);

    if (ws.tabs.empty()) return;
    auto& tab = ws.current();
    uint64_t total = nc_total_lines(tab.session);
    if (total == 0) return;

    const float step = 3.0f;
    const float usable_h = h - 12.0f;
    size_t max_mini_lines = (size_t)(usable_h / step);

    // Smoothly interpolate minimap camera window
    float target_start = 0.0f;
    if (total > max_mini_lines) {
        float max_offset = (float)(total - max_mini_lines);
        float progress = total > vis_rows ? tab.smooth_scroll / (float)(total - vis_rows) : 0.0f;
        target_start = std::clamp(progress * max_offset, 0.0f, max_offset);
    }
    size_t start_line = (size_t)target_start;

    // Smoothly gliding viewport slider box
    float vy = y + 6.0f + std::max(0.0f, tab.smooth_scroll - target_start) * step;
    float vh = std::clamp((float)vis_rows * step, 14.0f, usable_h);
    if (vy + vh > y + h - 4.0f) vy = y + h - 4.0f - vh;

    Color4 slider_bg = ws.dragging_minimap ? Color4{0.22f, 0.25f, 0.31f, 0.85f} : Color4{0.17f, 0.19f, 0.23f, 0.70f};
    r.rect(x + 1.0f, vy, w - 1.0f, vh, slider_bg);
    if (ws.dragging_minimap) {
        r.rect(x + 1.0f, vy, 2.0f, vh, BLUE);
    }

    // Active cursor hairline on minimap
    if (tab.row >= start_line && tab.row < start_line + max_mini_lines) {
        float cy = y + 6.0f + (float)(tab.row - start_line) * step;
        r.rect(x + 2.0f, cy, w - 3.0f, 2.0f, Color4{0.38f, 0.69f, 0.94f, 0.45f});
    }

    char line_buf[512]{};
    uint8_t kind_buf[512]{};
    for (size_t i = 0; i < max_mini_lines && (start_line + i) < total; ++i) {
        size_t r_idx = start_line + i;
        size_t len = nc_get_line(tab.session, r_idx, line_buf, sizeof(line_buf));
        if (len == 0) continue;
        nc_highlight_line(tab.session, r_idx, kind_buf, sizeof(kind_buf));

        size_t indent = 0;
        while (indent < len && line_buf[indent] == ' ') indent++;
        if (indent >= len) continue;

        float bx = x + 8.0f + std::min(28.0f, (float)indent * 1.2f);
        float bw = std::min(w - (bx - x) - 6.0f, (float)(len - indent) * 1.15f);
        float by = y + 6.0f + (float)i * step;
        r.rect(bx, by, std::max(bw, 3.0f), 2.0f, mini_token_color(kind_buf[indent]));
    }
}
