#pragma once
#include "renderer.hpp"
#include "theme.hpp"
#include "workspace.hpp"
#include <SDL3/SDL.h>
#include <cmath>
#include <vector>

struct MenuItem {
    const char* label;
    int action_id;
    Color4 color;
};

inline std::vector<MenuItem> get_context_items(ContextTarget target) {
    using namespace Zed;
    if (target == ContextTarget::Sidebar) {
        return {
            {"New File...",   1, TEXT_MAIN},
            {"New Folder...", 2, TEXT_MAIN},
            {"Rename...",     3, TEXT_MAIN},
            {"Delete",        4, RED},
        };
    }
    return {
        {"Cut",        10, TEXT_MAIN},
        {"Copy",       11, TEXT_MAIN},
        {"Paste",      12, TEXT_MAIN},
        {"Select All", 13, TEXT_MAIN},
    };
}

inline void render_context_menu(GpuRenderer& r, Workspace& ws) {
    using namespace Zed;
    if (ws.ctx_target == ContextTarget::None) return;

    auto items = get_context_items(ws.ctx_target);
    float mw = std::floor(r.cw() * 19.0f);
    float row_h = std::floor(r.lh() + 8.0f);
    float mh = (float)items.size() * row_h + 6.0f;

    ws.ctx_rect = {ws.ctx_x, ws.ctx_y, mw, mh};
    r.rect(ws.ctx_x, ws.ctx_y, mw, mh, BG_SIDEBAR);
    r.border(ws.ctx_x, ws.ctx_y, mw, mh, 1.0f, BORDER);

    for (size_t i = 0; i < items.size(); ++i) {
        float iy = ws.ctx_y + 3.0f + (float)i * row_h;
        RectF item_box{ws.ctx_x + 1.0f, iy, mw - 2.0f, row_h};
        if (item_box.contains(ws.mouse_x, ws.mouse_y)) {
            r.rect(item_box.x, item_box.y, item_box.w, item_box.h, BG_ACTIVE_ROW);
        }
        r.text(ws.ctx_x + 12.0f, iy + 4.0f, items[i].label, items[i].color);
    }
}
