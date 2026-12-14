#pragma once
#include "renderer.hpp"
#include "theme.hpp"
#include "workspace.hpp"
#include <algorithm>
#include <cmath>

inline Color4 mini_token_color(uint8_t k) {
    switch (k) {
        case 1: return {0.776f, 0.471f, 0.867f, 0.75f}; // Keyword
        case 2: return {0.898f, 0.753f, 0.482f, 0.75f}; // Type
        case 3: return {0.596f, 0.765f, 0.475f, 0.75f}; // String
        case 6: return {0.380f, 0.686f, 0.937f, 0.75f}; // Function
        default: return {0.435f, 0.467f, 0.522f, 0.55f};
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
    size_t max_mini_lines = (size_t)((h - 12.0f) / step);
    size_t start_line = 0;
    if (total > max_mini_lines && tab.scroll_y > max_mini_lines / 2) {
        start_line = std::min<size_t>(tab.scroll_y - max_mini_lines / 2, (size_t)total - max_mini_lines);
    }

    // Highlight current visible editor viewport on the minimap
    if (tab.scroll_y >= start_line && tab.scroll_y < start_line + max_mini_lines) {
        float vy = y + 6.0f + (float)(tab.scroll_y - start_line) * step;
        float vh = std::min(h - (vy - y), (float)vis_rows * step);
        r.rect(x + 1.0f, vy, w - 1.0f, std::max(vh, 8.0f), BG_ACTIVE_ROW);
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
        float bw = std::min(w - (bx - x) - 6.0f, (float)(len - indent) * 1.1f);
        float by = y + 6.0f + (float)i * step;
        r.rect(bx, by, std::max(bw, 3.0f), 2.0f, mini_token_color(kind_buf[indent]));
    }
}
