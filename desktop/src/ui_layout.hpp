#pragma once
#include "renderer.hpp"
#include "nodecode.h"
#include <cstdio>
#include <string>

struct RectF {
    float x, y, w, h;
    bool contains(float px, float py) const {
        return px >= x && px <= x + w && py >= y && py <= y + h;
    }
};

struct DesktopState {
    NcSession* session = nullptr;
    std::string file_path = "scratch.rs";
    std::string status = "GPU Native Ready | Ctrl+S: Save | Click [STATS] for Telemetry";
    size_t row = 0;
    size_t col = 0;
    size_t scroll_y = 0;
    bool show_stats = false;
    uint8_t selected_period = 3; // AllTime

    RectF btn_stats{};
    RectF btn_save{};
    RectF btn_quit{};
    RectF editor_rect{};
    RectF period_cards[4]{};
};

inline std::string fmt_commas(uint64_t val) {
    char buf[64]{};
    nc_format_commas(val, buf, sizeof(buf));
    return buf;
}

inline std::string fmt_bytes(uint64_t val) {
    char buf[64]{};
    nc_format_bytes(val, buf, sizeof(buf));
    return buf;
}

inline void render_desktop(GpuRenderer& r, DesktopState& st, int w, int h) {
    Color4 bg_canvas{0.02f, 0.02f, 0.03f, 1.0f};
    Color4 bg_bar{0.04f, 0.055f, 0.09f, 1.0f};
    Color4 border_dim{0.20f, 0.25f, 0.33f, 1.0f};
    Color4 ice_blue{0.38f, 0.65f, 0.98f, 1.0f};
    Color4 emerald{0.20f, 0.83f, 0.60f, 1.0f};
    Color4 amber{0.98f, 0.75f, 0.14f, 1.0f};
    Color4 coral{0.97f, 0.44f, 0.44f, 1.0f};
    Color4 violet{0.65f, 0.55f, 0.98f, 1.0f};

    r.begin_frame(w, h, bg_canvas);
    float pad = 8.0f;
    float bar_h = 38.0f;

    // Top Bar
    r.draw_rect(pad, pad, w - pad * 2, bar_h, bg_bar);
    r.draw_border(pad, pad, w - pad * 2, bar_h, 1.0f, border_dim);

    std::string header = "NODECODE v0.1.0 [GPU]  |  " + st.file_path +
        "  |  Lines: " + fmt_commas(nc_total_lines(st.session)) +
        "  |  Size: " + fmt_bytes(nc_total_bytes(st.session));
    r.draw_text(pad + 12.0f, pad + 8.0f, header, {0.58f, 0.77f, 0.99f, 1.0f});

    // Clickable Square Top Buttons
    float btn_w = 92.0f;
    st.btn_quit = {w - pad - btn_w, pad, btn_w, bar_h};
    st.btn_save = {st.btn_quit.x - btn_w - 6.0f, pad, btn_w, bar_h};
    st.btn_stats = {st.btn_save.x - btn_w - 6.0f, pad, btn_w, bar_h};

    auto draw_btn = [&](RectF b, const char* lbl, bool active, Color4 c) {
        r.draw_rect(b.x, b.y, b.w, b.h, active ? c : bg_bar);
        r.draw_border(b.x, b.y, b.w, b.h, 1.0f, c);
        r.draw_text(b.x + 16.0f, b.y + 8.0f, lbl, active ? bg_canvas : c);
    };
    draw_btn(st.btn_stats, "STATS", st.show_stats, violet);
    draw_btn(st.btn_save, "SAVE", false, amber);
    draw_btn(st.btn_quit, "QUIT", false, coral);

    // Main Workspace Area
    float body_y = pad * 2 + bar_h;
    float body_h = h - body_y - bar_h - pad * 2;
    st.editor_rect = {pad, body_y, w - pad * 2, body_h};
    r.draw_rect(st.editor_rect.x, st.editor_rect.y, st.editor_rect.w, st.editor_rect.h, bg_canvas);
    r.draw_border(st.editor_rect.x, st.editor_rect.y, st.editor_rect.w, st.editor_rect.h, 1.0f, ice_blue);

    if (st.show_stats) {
        const char* labels[4] = {"LAST 24 HOURS", "LAST 7 DAYS", "LAST 30 DAYS", "ALL TIME"};
        Color4 colors[4] = {ice_blue, emerald, amber, violet};
        float card_w = (st.editor_rect.w - 50.0f) / 4.0f;
        for (int i = 0; i < 4; ++i) {
            float cx = st.editor_rect.x + 10.0f + i * (card_w + 10.0f);
            float cy = st.editor_rect.y + 16.0f;
            st.period_cards[i] = {cx, cy, card_w, 140.0f};
            NcPeriodSummary sum = nc_query_stats(st.session, (uint8_t)i);
            r.draw_rect(cx, cy, card_w, 140.0f, bg_bar);
            r.draw_border(cx, cy, card_w, 140.0f, st.selected_period == i ? 2.0f : 1.0f, colors[i]);
            r.draw_text(cx + 12.0f, cy + 12.0f, labels[i], colors[i]);
            r.draw_text(cx + 12.0f, cy + 50.0f, "Lines: " + fmt_commas(sum.lines), {0.95f, 0.96f, 0.98f, 1.0f});
            r.draw_text(cx + 12.0f, cy + 82.0f, "Size:  " + fmt_bytes(sum.bytes), emerald);
            r.draw_text(cx + 12.0f, cy + 110.0f, "Saves: " + fmt_commas(sum.saves), border_dim);
        }
    } else {
        uint64_t total = nc_total_lines(st.session);
        size_t vis_rows = (size_t)((body_h - 16.0f) / r.line_height());
        if (st.row < st.scroll_y) st.scroll_y = st.row;
        if (vis_rows > 0 && st.row >= st.scroll_y + vis_rows) st.scroll_y = st.row + 1 - vis_rows;

        char line_buf[4096]{};
        uint8_t kind_buf[4096]{};
        for (size_t i = 0; i < vis_rows && (st.scroll_y + i) < total; ++i) {
            size_t r_idx = st.scroll_y + i;
            float ry = st.editor_rect.y + 8.0f + i * r.line_height();
            char num_str[16];
            std::snprintf(num_str, sizeof(num_str), "%4zu | ", r_idx + 1);
            r.draw_text(st.editor_rect.x + 10.0f, ry, num_str, border_dim);

            size_t len = nc_get_line(st.session, r_idx, line_buf, sizeof(line_buf));
            nc_highlight_line(st.session, r_idx, kind_buf, sizeof(kind_buf));
            float code_x = st.editor_rect.x + 10.0f + 7.0f * r.cell_width();
            r.draw_highlighted_text(code_x, ry, std::string(line_buf, len), kind_buf, len);

            if (r_idx == st.row) {
                float cur_x = code_x + st.col * r.cell_width();
                r.draw_rect(cur_x, ry + 2.0f, 2.0f, r.line_height() - 4.0f, ice_blue);
            }
        }
    }

    // Bottom Stats Strip
    float foot_y = h - pad - bar_h;
    r.draw_rect(pad, foot_y, w - pad * 2, bar_h, bg_bar);
    r.draw_border(pad, foot_y, w - pad * 2, bar_h, 1.0f, border_dim);
    NcPeriodSummary s24 = nc_query_stats(st.session, 0);
    NcPeriodSummary sall = nc_query_stats(st.session, 3);
    std::string footer = st.status + "   |   24h: " + fmt_commas(s24.lines) + " (" + fmt_bytes(s24.bytes) +
        ")   |   All-Time: " + fmt_commas(sall.lines) + " (" + fmt_bytes(sall.bytes) + ")";
    r.draw_text(pad + 12.0f, foot_y + 8.0f, footer, emerald);

    r.flush();
}
