#pragma once
#include "renderer.hpp"
#include "theme.hpp"
#include "workspace.hpp"
#include <cmath>
#include <cstdio>

inline std::string fmt_commas(uint64_t v) { char b[64]{}; nc_format_commas(v, b, sizeof(b)); return b; }
inline std::string fmt_bytes(uint64_t v)  { char b[64]{}; nc_format_bytes(v, b, sizeof(b)); return b; }

inline void render_zed_ui(GpuRenderer& r, Workspace& ws, int w, int h) {
    using namespace Zed;
    r.begin_frame(w, h, BG_EDITOR);

    const float tab_h  = std::floor(r.lh() + 12.0f);
    const float path_h = std::floor(r.lh() + 6.0f);
    const float foot_h = std::floor(r.lh() + 8.0f);
    const float side_w = ws.show_sidebar ? std::floor(r.cw() * 28.0f) : 0.0f;
    const float body_h = (float)h - tab_h - foot_h;

    // 1. Left Project Explorer (Zed-style collapsible tree + indent guides)
    if (ws.show_sidebar) {
        ws.sidebar_rect = {0, 0, side_w, (float)h - foot_h};
        r.rect(0, 0, side_w, (float)h - foot_h, BG_SIDEBAR);
        r.rect(side_w - 1.0f, 0, 1.0f, (float)h - foot_h, BORDER);
        r.text(14.0f, 6.0f, "PROJECT", TEXT_DIM);
        r.rect(0, tab_h - 1.0f, side_w, 1.0f, BORDER);

        float row_h = r.lh() + 4.0f;
        size_t max_rows = (size_t)((body_h - 10.0f) / row_h);
        for (size_t i = 0; i < max_rows && (ws.tree_scroll + i) < ws.tree.size(); ++i) {
            const auto& item = ws.tree[ws.tree_scroll + i];
            float iy = tab_h + 6.0f + i * row_h;
            bool open = !ws.tabs.empty() && ws.current().path == item.full_path;
            if (open) {
                r.rect(0, iy - 1.0f, side_w - 1.0f, row_h, BG_ACTIVE_ROW);
                r.rect(0, iy - 1.0f, 2.0f, row_h, BLUE);
            }
            for (int d = 1; d <= item.depth; ++d) {
                float gx = 12.0f + (float)(d * 2 - 1) * r.cw();
                r.rect(gx, iy - 1.0f, 1.0f, row_h, BORDER);
            }
            std::string marker = "  ";
            if (item.is_dir) marker = ws.collapsed_dirs.contains(item.full_path) ? "> " : "v ";
            std::string lbl = std::string(item.depth * 2, ' ') + marker + item.name;
            r.text(12.0f, iy, lbl, item.is_dir ? BLUE : (open ? TEXT_MAIN : TEXT_DIM));
        }
    }

    // 2. Top Tab Strip
    float mx = side_w, mw = (float)w - side_w;
    r.rect(mx, 0, mw, tab_h, BG_SIDEBAR);
    r.rect(mx, tab_h - 1.0f, mw, 1.0f, BORDER);

    float btn_tw = std::floor(r.cw() * 4.0f);
    ws.btn_tree = {mx, 0, btn_tw, tab_h};
    r.text(mx + 10.0f, 6.0f, ws.show_sidebar ? "<<" : ">>", TEXT_DIM);
    r.rect(mx + btn_tw, 0, 1.0f, tab_h, BORDER);

    float act_w = std::floor(r.cw() * 8.0f);
    ws.btn_stats   = {(float)w - act_w, 0, act_w, tab_h};
    ws.btn_save    = {ws.btn_stats.x - act_w, 0, act_w, tab_h};
    ws.btn_run     = {ws.btn_save.x - act_w - 6.0f, 0, act_w + 6.0f, tab_h};
    ws.btn_palette = {ws.btn_run.x - act_w - 10.0f, 0, act_w + 10.0f, tab_h};

    float tx = mx + btn_tw + 1.0f;
    for (size_t i = 0; i < ws.tabs.size() && i < 8; ++i) {
        std::string tab_lbl = ws.tabs[i].title + (ws.tabs[i].dirty ? " *" : "");
        float tw = std::floor((float)(tab_lbl.size() + 6) * r.cw());
        if (tx + tw > ws.btn_palette.x - 8.0f) break;
        ws.tab_rects[i] = {tx, 0, tw, tab_h};
        bool active = !ws.show_stats && (i == ws.active_tab);
        if (active) {
            r.rect(tx, 0, tw, tab_h, BG_EDITOR);
            r.rect(tx, 0, tw, 2.0f, BLUE);
        }
        r.text(tx + std::floor(r.cw() * 1.5f), 6.0f, tab_lbl, active ? TEXT_MAIN : TEXT_DIM);
        float cx = tx + tw - std::floor(r.cw() * 2.2f);
        ws.tab_close_rects[i] = {cx, 0, std::floor(r.cw() * 2.2f), tab_h};
        r.text(cx + 4.0f, 6.0f, "x", TEXT_DIM);
        r.rect(tx + tw, 0, 1.0f, tab_h, BORDER);
        tx += tw + 1.0f;
    }

    if (ws.show_stats) r.rect(ws.btn_stats.x, 0, ws.btn_stats.w, tab_h, BG_ACTIVE_ROW);
    r.text(ws.btn_palette.x + 10.0f, 6.0f, "Find ^P", TEXT_DIM);
    r.text(ws.btn_run.x + 12.0f, 6.0f, "Run F5", GREEN);
    r.text(ws.btn_save.x + 14.0f, 6.0f, "Save", AMBER);
    r.text(ws.btn_stats.x + 14.0f, 6.0f, "Stats", ws.show_stats ? VIOLET : TEXT_MAIN);

    // 3. Breadcrumb Sub-bar + Editor / Stats Canvas
    ws.editor_rect = {mx, tab_h, mw, body_h};
    if (ws.show_stats && !ws.tabs.empty()) {
        NcSession* sess = ws.current().session;
        r.text(mx + 28.0f, tab_h + 24.0f, "CODING TELEMETRY  //  PERIOD & ALL-TIME STATS", TEXT_MAIN);
        const char* names[4] = {"LAST 24 HOURS", "LAST 7 DAYS", "LAST 30 DAYS", "ALL TIME"};
        Color4 accents[4] = {BLUE, GREEN, AMBER, VIOLET};
        float card_w = std::floor((mw - 86.0f) / 4.0f);
        float card_h = std::floor(r.lh() * 6.5f);
        for (int i = 0; i < 4; ++i) {
            float cx = mx + 28.0f + i * (card_w + 10.0f);
            float cy = tab_h + 64.0f;
            ws.period_cards[i] = {cx, cy, card_w, card_h};
            NcPeriodSummary sum = nc_query_stats(sess, (uint8_t)i);
            r.rect(cx, cy, card_w, card_h, BG_SIDEBAR);
            r.border(cx, cy, card_w, card_h, 1.0f, ws.selected_period == i ? accents[i] : BORDER);
            r.text(cx + 14.0f, cy + 12.0f, names[i], accents[i]);
            r.text(cx + 14.0f, cy + 16.0f + r.lh() * 1.5f, fmt_commas(sum.lines) + " lines", TEXT_MAIN);
            r.text(cx + 14.0f, cy + 16.0f + r.lh() * 2.8f, fmt_bytes(sum.bytes), GREEN);
            r.text(cx + 14.0f, cy + 16.0f + r.lh() * 4.1f, fmt_commas(sum.saves) + " saves", TEXT_DIM);
        }
    } else if (!ws.tabs.empty()) {
        auto& tab = ws.current();
        r.rect(mx, tab_h, mw, path_h, BG_PANEL);
        r.rect(mx, tab_h + path_h - 1.0f, mw, 1.0f, BORDER);
        r.text(mx + 16.0f, tab_h + 3.0f, ws.breadcrumb(), TEXT_DIM);

        float code_top = tab_h + path_h;
        float runner_h = ws.show_runner ? std::floor((body_h - path_h) * 0.30f) : 0.0f;
        float code_h = body_h - path_h - runner_h;
        size_t vis_rows = (size_t)((code_h - 12.0f) / r.lh());
        if (tab.row < tab.scroll_y) tab.scroll_y = tab.row;
        if (vis_rows > 0 && tab.row >= tab.scroll_y + vis_rows) tab.scroll_y = tab.row + 1 - vis_rows;

        float gutter_w = std::floor(r.cw() * 6.5f);
        r.rect(mx + gutter_w, code_top, 1.0f, code_h, BORDER);

        uint64_t total = nc_total_lines(tab.session);
        char line_buf[4096]{};
        uint8_t kind_buf[4096]{};

        for (size_t i = 0; i < vis_rows && (tab.scroll_y + i) < total; ++i) {
            size_t r_idx = tab.scroll_y + i;
            float ry = std::floor(code_top + 8.0f + i * r.lh());
            if (r_idx == tab.row) r.rect(mx, ry, mw, r.lh(), BG_ACTIVE_ROW);

            char num[16];
            std::snprintf(num, sizeof(num), "%4zu", r_idx + 1);
            r.text(mx + 10.0f, ry, num, r_idx == tab.row ? TEXT_MAIN : TEXT_DIM);

            size_t len = nc_get_line(tab.session, r_idx, line_buf, sizeof(line_buf));
            nc_highlight_line(tab.session, r_idx, kind_buf, sizeof(kind_buf));
            float code_x = std::floor(mx + gutter_w + 16.0f);
            r.code_text(code_x, ry, std::string(line_buf, len), kind_buf, len);

            if (r_idx == tab.row) {
                float cur_x = std::floor(code_x + tab.col * r.cw());
                r.rect(cur_x, ry + 2.0f, 2.0f, r.lh() - 4.0f, BLUE);
            }
        }

        if (ws.show_runner) {
            float ry = code_top + code_h;
            r.rect(mx, ry, mw, runner_h, BG_SIDEBAR);
            r.rect(mx, ry, mw, 1.0f, BORDER);
            r.text(mx + 14.0f, ry + 6.0f, "OUTPUT (Esc to close)", GREEN);
            size_t pos = 0, ln = 0;
            while (pos < ws.runner_output.size() && ln < 6) {
                size_t nl = ws.runner_output.find('\n', pos);
                std::string sub = ws.runner_output.substr(pos, nl == std::string::npos ? std::string::npos : nl - pos);
                r.text(mx + 14.0f, ry + 10.0f + (ln + 1) * r.lh(), sub, TEXT_MAIN);
                if (nl == std::string::npos) break;
                pos = nl + 1; ln++;
            }
        }
    }

    // 4. Zed Quick-Open File Palette Overlay (Ctrl+P)
    if (ws.show_palette) {
        float pw = std::floor(std::min(680.0f, (float)w * 0.55f));
        float px = std::floor(((float)w - pw) * 0.5f);
        float py = tab_h + 16.0f;
        auto matches = ws.filtered_files();
        size_t show_n = std::min<size_t>(8, matches.size());
        float ph = std::floor((show_n + 2) * (r.lh() + 6.0f));

        r.rect(px, py, pw, ph, BG_SIDEBAR);
        r.border(px, py, pw, ph, 1.0f, BLUE);
        r.text(px + 14.0f, py + 8.0f, "> " + ws.palette_query + "_", TEXT_MAIN);
        r.rect(px, py + r.lh() + 12.0f, pw, 1.0f, BORDER);

        for (size_t i = 0; i < show_n; ++i) {
            float ry = py + r.lh() + 18.0f + i * (r.lh() + 4.0f);
            if (i == ws.palette_idx) r.rect(px + 1.0f, ry - 2.0f, pw - 2.0f, r.lh() + 4.0f, BG_ACTIVE_ROW);
            r.text(px + 14.0f, ry, matches[i].full_path, i == ws.palette_idx ? BLUE : TEXT_DIM);
        }
    }

    // 5. Slim Zed Status Footer
    float fy = (float)h - foot_h;
    r.rect(0, fy, (float)w, foot_h, BG_SIDEBAR);
    r.rect(0, fy, (float)w, 1.0f, BORDER);

    if (!ws.tabs.empty()) {
        const auto& tab = ws.current();
        NcPeriodSummary s24 = nc_query_stats(tab.session, 0);
        NcPeriodSummary sall = nc_query_stats(tab.session, 3);
        char pos_buf[64];
        std::snprintf(pos_buf, sizeof(pos_buf), "Ln %zu, Col %zu  |  %s", tab.row + 1, tab.col + 1, ws.language_label().c_str());

        std::string left = std::string(pos_buf) + "  |  " +
            fmt_commas(nc_total_lines(tab.session)) + " lines (" + fmt_bytes(nc_total_bytes(tab.session)) + ")";
        std::string right = "24h: " + fmt_commas(s24.lines) + " (" + fmt_bytes(s24.bytes) +
            ")  |  All-Time: " + fmt_commas(sall.lines) + " (" + fmt_bytes(sall.bytes) + ")";
        r.text(14.0f, fy + 4.0f, left, TEXT_DIM);

cat << 'EOF' > desktop/src/ui_layout.hpp
#pragma once
#include "renderer.hpp"
#include "theme.hpp"
#include "workspace.hpp"
#include <cmath>
#include <cstdio>

inline std::string fmt_commas(uint64_t v) { char b[64]{}; nc_format_commas(v, b, sizeof(b)); return b; }
inline std::string fmt_bytes(uint64_t v)  { char b[64]{}; nc_format_bytes(v, b, sizeof(b)); return b; }

inline void render_zed_ui(GpuRenderer& r, Workspace& ws, int w, int h) {
    using namespace Zed;
    r.begin_frame(w, h, BG_EDITOR);

    const float tab_h  = std::floor(r.lh() + 12.0f);
    const float path_h = std::floor(r.lh() + 6.0f);
    const float foot_h = std::floor(r.lh() + 8.0f);
    const float side_w = ws.show_sidebar ? std::floor(r.cw() * 28.0f) : 0.0f;
    const float body_h = (float)h - tab_h - foot_h;

    // 1. Left Project Explorer (Zed-style collapsible tree + indent guides)
    if (ws.show_sidebar) {
        ws.sidebar_rect = {0, 0, side_w, (float)h - foot_h};
        r.rect(0, 0, side_w, (float)h - foot_h, BG_SIDEBAR);
        r.rect(side_w - 1.0f, 0, 1.0f, (float)h - foot_h, BORDER);
        r.text(14.0f, 6.0f, "PROJECT", TEXT_DIM);
        r.rect(0, tab_h - 1.0f, side_w, 1.0f, BORDER);

        float row_h = r.lh() + 4.0f;
        size_t max_rows = (size_t)((body_h - 10.0f) / row_h);
        for (size_t i = 0; i < max_rows && (ws.tree_scroll + i) < ws.tree.size(); ++i) {
            const auto& item = ws.tree[ws.tree_scroll + i];
            float iy = tab_h + 6.0f + i * row_h;
            bool open = !ws.tabs.empty() && ws.current().path == item.full_path;
            if (open) {
                r.rect(0, iy - 1.0f, side_w - 1.0f, row_h, BG_ACTIVE_ROW);
                r.rect(0, iy - 1.0f, 2.0f, row_h, BLUE);
            }
            for (int d = 1; d <= item.depth; ++d) {
                float gx = 12.0f + (float)(d * 2 - 1) * r.cw();
                r.rect(gx, iy - 1.0f, 1.0f, row_h, BORDER);
            }
            std::string marker = "  ";
            if (item.is_dir) marker = ws.collapsed_dirs.contains(item.full_path) ? "> " : "v ";
            std::string lbl = std::string(item.depth * 2, ' ') + marker + item.name;
            r.text(12.0f, iy, lbl, item.is_dir ? BLUE : (open ? TEXT_MAIN : TEXT_DIM));
        }
    }

    // 2. Top Tab Strip
    float mx = side_w, mw = (float)w - side_w;
    r.rect(mx, 0, mw, tab_h, BG_SIDEBAR);
    r.rect(mx, tab_h - 1.0f, mw, 1.0f, BORDER);

    float btn_tw = std::floor(r.cw() * 4.0f);
    ws.btn_tree = {mx, 0, btn_tw, tab_h};
    r.text(mx + 10.0f, 6.0f, ws.show_sidebar ? "<<" : ">>", TEXT_DIM);
    r.rect(mx + btn_tw, 0, 1.0f, tab_h, BORDER);

    float act_w = std::floor(r.cw() * 8.0f);
    ws.btn_stats   = {(float)w - act_w, 0, act_w, tab_h};
    ws.btn_save    = {ws.btn_stats.x - act_w, 0, act_w, tab_h};
    ws.btn_run     = {ws.btn_save.x - act_w - 6.0f, 0, act_w + 6.0f, tab_h};
    ws.btn_palette = {ws.btn_run.x - act_w - 10.0f, 0, act_w + 10.0f, tab_h};

    float tx = mx + btn_tw + 1.0f;
    for (size_t i = 0; i < ws.tabs.size() && i < 8; ++i) {
        std::string tab_lbl = ws.tabs[i].title + (ws.tabs[i].dirty ? " *" : "");
        float tw = std::floor((float)(tab_lbl.size() + 6) * r.cw());
        if (tx + tw > ws.btn_palette.x - 8.0f) break;
        ws.tab_rects[i] = {tx, 0, tw, tab_h};
        bool active = !ws.show_stats && (i == ws.active_tab);
        if (active) {
            r.rect(tx, 0, tw, tab_h, BG_EDITOR);
            r.rect(tx, 0, tw, 2.0f, BLUE);
        }
        r.text(tx + std::floor(r.cw() * 1.5f), 6.0f, tab_lbl, active ? TEXT_MAIN : TEXT_DIM);
        float cx = tx + tw - std::floor(r.cw() * 2.2f);
        ws.tab_close_rects[i] = {cx, 0, std::floor(r.cw() * 2.2f), tab_h};
        r.text(cx + 4.0f, 6.0f, "x", TEXT_DIM);
        r.rect(tx + tw, 0, 1.0f, tab_h, BORDER);
        tx += tw + 1.0f;
    }

    if (ws.show_stats) r.rect(ws.btn_stats.x, 0, ws.btn_stats.w, tab_h, BG_ACTIVE_ROW);
    r.text(ws.btn_palette.x + 10.0f, 6.0f, "Find ^P", TEXT_DIM);
    r.text(ws.btn_run.x + 12.0f, 6.0f, "Run F5", GREEN);
    r.text(ws.btn_save.x + 14.0f, 6.0f, "Save", AMBER);
    r.text(ws.btn_stats.x + 14.0f, 6.0f, "Stats", ws.show_stats ? VIOLET : TEXT_MAIN);

    // 3. Breadcrumb Sub-bar + Editor / Stats Canvas
    ws.editor_rect = {mx, tab_h, mw, body_h};
    if (ws.show_stats && !ws.tabs.empty()) {
        NcSession* sess = ws.current().session;
        r.text(mx + 28.0f, tab_h + 24.0f, "CODING TELEMETRY  //  PERIOD & ALL-TIME STATS", TEXT_MAIN);
        const char* names[4] = {"LAST 24 HOURS", "LAST 7 DAYS", "LAST 30 DAYS", "ALL TIME"};
        Color4 accents[4] = {BLUE, GREEN, AMBER, VIOLET};
        float card_w = std::floor((mw - 86.0f) / 4.0f);
        float card_h = std::floor(r.lh() * 6.5f);
        for (int i = 0; i < 4; ++i) {
            float cx = mx + 28.0f + i * (card_w + 10.0f);
            float cy = tab_h + 64.0f;
            ws.period_cards[i] = {cx, cy, card_w, card_h};
            NcPeriodSummary sum = nc_query_stats(sess, (uint8_t)i);
            r.rect(cx, cy, card_w, card_h, BG_SIDEBAR);
            r.border(cx, cy, card_w, card_h, 1.0f, ws.selected_period == i ? accents[i] : BORDER);
            r.text(cx + 14.0f, cy + 12.0f, names[i], accents[i]);
            r.text(cx + 14.0f, cy + 16.0f + r.lh() * 1.5f, fmt_commas(sum.lines) + " lines", TEXT_MAIN);
            r.text(cx + 14.0f, cy + 16.0f + r.lh() * 2.8f, fmt_bytes(sum.bytes), GREEN);
            r.text(cx + 14.0f, cy + 16.0f + r.lh() * 4.1f, fmt_commas(sum.saves) + " saves", TEXT_DIM);
        }
    } else if (!ws.tabs.empty()) {
        auto& tab = ws.current();
        r.rect(mx, tab_h, mw, path_h, BG_PANEL);
        r.rect(mx, tab_h + path_h - 1.0f, mw, 1.0f, BORDER);
        r.text(mx + 16.0f, tab_h + 3.0f, ws.breadcrumb(), TEXT_DIM);

        float code_top = tab_h + path_h;
        float runner_h = ws.show_runner ? std::floor((body_h - path_h) * 0.30f) : 0.0f;
        float code_h = body_h - path_h - runner_h;
        size_t vis_rows = (size_t)((code_h - 12.0f) / r.lh());
        if (tab.row < tab.scroll_y) tab.scroll_y = tab.row;
        if (vis_rows > 0 && tab.row >= tab.scroll_y + vis_rows) tab.scroll_y = tab.row + 1 - vis_rows;

        float gutter_w = std::floor(r.cw() * 6.5f);
        r.rect(mx + gutter_w, code_top, 1.0f, code_h, BORDER);

        uint64_t total = nc_total_lines(tab.session);
        char line_buf[4096]{};
        uint8_t kind_buf[4096]{};

        for (size_t i = 0; i < vis_rows && (tab.scroll_y + i) < total; ++i) {
            size_t r_idx = tab.scroll_y + i;
            float ry = std::floor(code_top + 8.0f + i * r.lh());
            if (r_idx == tab.row) r.rect(mx, ry, mw, r.lh(), BG_ACTIVE_ROW);

            char num[16];
            std::snprintf(num, sizeof(num), "%4zu", r_idx + 1);
            r.text(mx + 10.0f, ry, num, r_idx == tab.row ? TEXT_MAIN : TEXT_DIM);

            size_t len = nc_get_line(tab.session, r_idx, line_buf, sizeof(line_buf));
            nc_highlight_line(tab.session, r_idx, kind_buf, sizeof(kind_buf));
            float code_x = std::floor(mx + gutter_w + 16.0f);
            r.code_text(code_x, ry, std::string(line_buf, len), kind_buf, len);

            if (r_idx == tab.row) {
                float cur_x = std::floor(code_x + tab.col * r.cw());
                r.rect(cur_x, ry + 2.0f, 2.0f, r.lh() - 4.0f, BLUE);
            }
        }

        if (ws.show_runner) {
            float ry = code_top + code_h;
            r.rect(mx, ry, mw, runner_h, BG_SIDEBAR);
            r.rect(mx, ry, mw, 1.0f, BORDER);
            r.text(mx + 14.0f, ry + 6.0f, "OUTPUT (Esc to close)", GREEN);
            size_t pos = 0, ln = 0;
            while (pos < ws.runner_output.size() && ln < 6) {
                size_t nl = ws.runner_output.find('\n', pos);
                std::string sub = ws.runner_output.substr(pos, nl == std::string::npos ? std::string::npos : nl - pos);
                r.text(mx + 14.0f, ry + 10.0f + (ln + 1) * r.lh(), sub, TEXT_MAIN);
                if (nl == std::string::npos) break;
                pos = nl + 1; ln++;
            }
        }
    }

    // 4. Zed Quick-Open File Palette Overlay (Ctrl+P)
    if (ws.show_palette) {
        float pw = std::floor(std::min(680.0f, (float)w * 0.55f));
        float px = std::floor(((float)w - pw) * 0.5f);
        float py = tab_h + 16.0f;
        auto matches = ws.filtered_files();
        size_t show_n = std::min<size_t>(8, matches.size());
        float ph = std::floor((show_n + 2) * (r.lh() + 6.0f));

        r.rect(px, py, pw, ph, BG_SIDEBAR);
        r.border(px, py, pw, ph, 1.0f, BLUE);
        r.text(px + 14.0f, py + 8.0f, "> " + ws.palette_query + "_", TEXT_MAIN);
        r.rect(px, py + r.lh() + 12.0f, pw, 1.0f, BORDER);

        for (size_t i = 0; i < show_n; ++i) {
            float ry = py + r.lh() + 18.0f + i * (r.lh() + 4.0f);
            if (i == ws.palette_idx) r.rect(px + 1.0f, ry - 2.0f, pw - 2.0f, r.lh() + 4.0f, BG_ACTIVE_ROW);
            r.text(px + 14.0f, ry, matches[i].full_path, i == ws.palette_idx ? BLUE : TEXT_DIM);
        }
    }

    // 5. Slim Zed Status Footer
    float fy = (float)h - foot_h;
    r.rect(0, fy, (float)w, foot_h, BG_SIDEBAR);
    r.rect(0, fy, (float)w, 1.0f, BORDER);

    if (!ws.tabs.empty()) {
        const auto& tab = ws.current();
        NcPeriodSummary s24 = nc_query_stats(tab.session, 0);
        NcPeriodSummary sall = nc_query_stats(tab.session, 3);
        char pos_buf[64];
        std::snprintf(pos_buf, sizeof(pos_buf), "Ln %zu, Col %zu  |  %s", tab.row + 1, tab.col + 1, ws.language_label().c_str());

        std::string left = std::string(pos_buf) + "  |  " +
            fmt_commas(nc_total_lines(tab.session)) + " lines (" + fmt_bytes(nc_total_bytes(tab.session)) + ")";
        std::string right = "24h: " + fmt_commas(s24.lines) + " (" + fmt_bytes(s24.bytes) +
            ")  |  All-Time: " + fmt_commas(sall.lines) + " (" + fmt_bytes(sall.bytes) + ")";
        r.text(14.0f, fy + 4.0f, left, TEXT_DIM);
r.text((float)w - (float)right.size() * r.cw() - 16.0f, fy + 4.0f, right, GREEN);
}
r.flush();
}
