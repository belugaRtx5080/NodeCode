#pragma once
#include "renderer.hpp"
#include "theme.hpp"
#include "workspace.hpp"
#include <cmath>
#include <cstdio>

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

inline void render_zed_ui(GpuRenderer& r, Workspace& ws, int w, int h) {
    using namespace ZedTheme;
    r.begin_frame(w, h, BG_EDITOR);

    const float tab_h = std::floor(r.line_height() + 14.0f);
    const float foot_h = std::floor(r.line_height() + 8.0f);
    const float side_w = ws.show_sidebar ? std::floor(r.cell_width() * 28.0f) : 0.0f;
    const float body_h = (float)h - tab_h - foot_h;

    // 1. Left File Tree Sidebar
    if (ws.show_sidebar) {
        ws.sidebar_rect = {0, 0, side_w, (float)h - foot_h};
        r.draw_rect(0, 0, side_w, (float)h - foot_h, BG_SIDEBAR);
        r.draw_rect(side_w - 1.0f, 0, 1.0f, (float)h - foot_h, BORDER);
        r.draw_text(14.0f, 7.0f, "EXPLORER", TEXT_MUTED);
        r.draw_rect(0, tab_h - 1.0f, side_w, 1.0f, BORDER);

        float row_h = r.line_height() + 4.0f;
        size_t max_items = (size_t)((body_h - 10.0f) / row_h);
        for (size_t i = 0; i < max_items && (ws.tree_scroll + i) < ws.tree.size(); ++i) {
            const auto& item = ws.tree[ws.tree_scroll + i];
            float iy = tab_h + 6.0f + i * row_h;
            bool is_open = !ws.tabs.empty() && ws.current().path == item.full_path;
            if (is_open) r.draw_rect(0, iy - 1.0f, side_w - 1.0f, row_h, BG_ACTIVE_ROW);
            std::string label = std::string(item.depth * 2, ' ') + (item.is_dir ? "+ " : "  ") + item.name;
            r.draw_text(12.0f, iy, label, item.is_dir ? ACCENT_BLUE : (is_open ? TEXT_PRIMARY : TEXT_MUTED));
        }
    }

    // 2. Top Tab Bar
    float main_x = side_w;
    float main_w = (float)w - side_w;
    r.draw_rect(main_x, 0, main_w, tab_h, BG_SIDEBAR);
    r.draw_rect(main_x, tab_h - 1.0f, main_w, 1.0f, BORDER);

    float btn_tree_w = std::floor(r.cell_width() * 4.5f);
    ws.btn_toggle_tree = {main_x, 0, btn_tree_w, tab_h};
    r.draw_text(main_x + 12.0f, 7.0f, ws.show_sidebar ? "<<" : ">>", TEXT_MUTED);
    r.draw_rect(main_x + btn_tree_w, 0, 1.0f, tab_h, BORDER);

    // Right-aligned action buttons
    float act_w = std::floor(r.cell_width() * 9.0f);
    ws.btn_stats = {(float)w - act_w, 0, act_w, tab_h};
    ws.btn_save  = {ws.btn_stats.x - act_w, 0, act_w, tab_h};
    ws.btn_run   = {ws.btn_save.x - act_w - 8.0f, 0, act_w + 8.0f, tab_h};

    float tx = main_x + btn_tree_w + 1.0f;
    for (size_t i = 0; i < ws.tabs.size() && i < 8; ++i) {
        float tw = std::floor((float)(ws.tabs[i].title.size() + 4) * r.cell_width());
        if (tx + tw > ws.btn_run.x - 10.0f) break;
        ws.tab_rects[i] = {tx, 0, tw, tab_h};
        bool active = !ws.show_stats && (i == ws.active_tab);
        if (active) {
            r.draw_rect(tx, 0, tw, tab_h, BG_TAB_ACTIVE);
            r.draw_rect(tx, 0, tw, 2.0f, ACCENT_BLUE);
        }
        r.draw_text(tx + std::floor(r.cell_width() * 2.0f), 7.0f, ws.tabs[i].title, active ? TEXT_PRIMARY : TEXT_MUTED);
        r.draw_rect(tx + tw, 0, 1.0f, tab_h, BORDER);
        tx += tw + 1.0f;
    }

    if (ws.show_stats) r.draw_rect(ws.btn_stats.x, 0, ws.btn_stats.w, tab_h, BG_ACTIVE_ROW);
    r.draw_text(ws.btn_run.x + 12.0f, 7.0f, "Run F5", ACCENT_GREEN);
    r.draw_text(ws.btn_save.x + 14.0f, 7.0f, "Save", ACCENT_AMBER);
    r.draw_text(ws.btn_stats.x + 14.0f, 7.0f, "Stats", ws.show_stats ? ACCENT_VIOLET : TEXT_PRIMARY);

    // 3. Main Canvas: Stats Dashboard or Code Editor
    ws.editor_rect = {main_x, tab_h, main_w, body_h};
    if (ws.show_stats && !ws.tabs.empty()) {
        NcSession* sess = ws.current().session;
        r.draw_text(main_x + 28.0f, tab_h + 22.0f, "CODING TELEMETRY  //  PERIOD & ALL-TIME BREAKDOWN", TEXT_PRIMARY);
        const char* names[4] = {"LAST 24 HOURS", "LAST 7 DAYS", "LAST 30 DAYS", "ALL TIME"};
        Color4 accents[4] = {ACCENT_BLUE, ACCENT_GREEN, ACCENT_AMBER, ACCENT_VIOLET};
        float card_w = std::floor((main_w - 86.0f) / 4.0f);
        float card_h = std::floor(r.line_height() * 6.5f);

        for (int i = 0; i < 4; ++i) {
            float cx = main_x + 28.0f + i * (card_w + 10.0f);
            float cy = tab_h + 62.0f;
            ws.period_cards[i] = {cx, cy, card_w, card_h};
            NcPeriodSummary sum = nc_query_stats(sess, (uint8_t)i);
            r.draw_rect(cx, cy, card_w, card_h, BG_SIDEBAR);
            r.draw_border(cx, cy, card_w, card_h, 1.0f, ws.selected_period == i ? accents[i] : BORDER);
            r.draw_text(cx + 14.0f, cy + 12.0f, names[i], accents[i]);
            r.draw_text(cx + 14.0f, cy + 16.0f + r.line_height() * 1.5f, fmt_commas(sum.lines) + " lines", TEXT_PRIMARY);
            r.draw_text(cx + 14.0f, cy + 16.0f + r.line_height() * 2.8f, fmt_bytes(sum.bytes), ACCENT_GREEN);
            r.draw_text(cx + 14.0f, cy + 16.0f + r.line_height() * 4.1f, fmt_commas(sum.saves) + " saves", TEXT_MUTED);
        }
    } else if (!ws.tabs.empty()) {
        auto& tab = ws.current();
        float runner_h = ws.show_runner ? std::floor(body_h * 0.30f) : 0.0f;
        float code_h = body_h - runner_h;
        size_t vis_rows = (size_t)((code_h - 16.0f) / r.line_height());
        if (tab.row < tab.scroll_y) tab.scroll_y = tab.row;
        if (vis_rows > 0 && tab.row >= tab.scroll_y + vis_rows) tab.scroll_y = tab.row + 1 - vis_rows;

        float gutter_w = std::floor(r.cell_width() * 6.5f);
        r.draw_rect(main_x + gutter_w, tab_h, 1.0f, code_h, BORDER);

        uint64_t total = nc_total_lines(tab.session);
        char line_buf[4096]{};
        uint8_t kind_buf[4096]{};

        for (size_t i = 0; i < vis_rows && (tab.scroll_y + i) < total; ++i) {
            size_t r_idx = tab.scroll_y + i;
            float ry = std::floor(tab_h + 10.0f + i * r.line_height());
            if (r_idx == tab.row) {
                r.draw_rect(main_x, ry, main_w, r.line_height(), BG_ACTIVE_ROW);
            }
            char num[16];
            std::snprintf(num, sizeof(num), "%4zu", r_idx + 1);
            r.draw_text(main_x + 10.0f, ry, num, r_idx == tab.row ? TEXT_PRIMARY : TEXT_MUTED);

            size_t len = nc_get_line(tab.session, r_idx, line_buf, sizeof(line_buf));
            nc_highlight_line(tab.session, r_idx, kind_buf, sizeof(kind_buf));
            float code_x = std::floor(main_x + gutter_w + 14.0f);
            r.draw_highlighted_text(code_x, ry, std::string(line_buf, len), kind_buf, len);

            if (r_idx == tab.row) {
                float cur_x = std::floor(code_x + tab.col * r.cell_width());
                r.draw_rect(cur_x, ry + 2.0f, 2.0f, r.line_height() - 4.0f, ACCENT_BLUE);
            }
        }

        if (ws.show_runner) {
            float ry = tab_h + code_h;
            r.draw_rect(main_x, ry, main_w, runner_h, BG_SIDEBAR);
            r.draw_rect(main_x, ry, main_w, 1.0f, BORDER);
            r.draw_text(main_x + 14.0f, ry + 6.0f, "TERMINAL OUTPUT (Esc to close)", ACCENT_GREEN);
            size_t pos = 0, line_no = 0;
            while (pos < ws.runner_output.size() && line_no < 6) {
                size_t nl = ws.runner_output.find('\n', pos);
                std::string sub = ws.runner_output.substr(pos, nl == std::string::npos ? std::string::npos : nl - pos);
                r.draw_text(main_x + 14.0f, ry + 10.0f + (line_no + 1) * r.line_height(), sub, TEXT_PRIMARY);
                if (nl == std::string::npos) break;
                pos = nl + 1;
                line_no++;
            }
        }
    }

    // 4. Slim Zed Status Footer
    float fy = (float)h - foot_h;
    r.draw_rect(0, fy, (float)w, foot_h, BG_SIDEBAR);
    r.draw_rect(0, fy, (float)w, 1.0f, BORDER);

    if (!ws.tabs.empty()) {
        NcSession* sess = ws.current().session;
        NcPeriodSummary s24 = nc_query_stats(sess, 0);
        NcPeriodSummary sall = nc_query_stats(sess, 3);
        std::string left = "NodeCode v0.1.3  |  " + ws.status_text +
            "  |  " + fmt_commas(nc_total_lines(sess)) + " lines (" + fmt_bytes(nc_total_bytes(sess)) + ")";
        std::string right = "24h: " + fmt_commas(s24.lines) + " (" + fmt_bytes(s24.bytes) +
            ")  |  All-Time: " + fmt_commas(sall.lines) + " (" + fmt_bytes(sall.bytes) + ")";
        r.draw_text(12.0f, fy + 4.0f, left, TEXT_MUTED);
        float rw = (float)right.size() * r.cell_width();
        r.draw_text((float)w - rw - 16.0f, fy + 4.0f, right, ACCENT_GREEN);
    }

    r.flush();
}
