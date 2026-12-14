#include "renderer.hpp"
#include "ui_layout.hpp"
#include <SDL3/SDL.h>
#include <cstdio>

static void locate_cursor(GpuRenderer& r, Workspace& ws, float mx, float my, float tab_h, float path_h) {
    auto& tab = ws.current();
    uint64_t total = nc_total_lines(tab.session);
    if (total == 0) return;
    float rel_y = std::max(0.0f, my - tab_h - path_h - 8.0f);
    size_t r_idx = std::min<size_t>(tab.scroll_y + (size_t)(rel_y / r.lh()), (size_t)total - 1);
    tab.row = r_idx;
    float code_x = ws.editor_rect.x + std::floor(r.cw() * 6.5f) + 16.0f;
    char buf[4096]{};
    size_t len = nc_get_line(tab.session, tab.row, buf, sizeof(buf));
    size_t c = mx > code_x ? (size_t)((mx - code_x) / r.cw()) : 0;
    tab.col = std::min(c, len);
}

static void copy_or_cut(Workspace& ws, bool cut) {
    if (ws.tabs.empty()) return;
    auto& tab = ws.current();
    if (!tab.has_sel || (tab.sel_row == tab.row && tab.sel_col == tab.col)) return;
    std::string clip(65536, '\0');
    size_t n = nc_extract_range(tab.session, tab.sel_row, tab.sel_col, tab.row, tab.col, clip.data(), clip.size());
    clip.resize(n);
    SDL_SetClipboardText(clip.c_str());
    if (cut) ws.delete_selection_if_any();
    ws.status_text = cut ? "Cut" : "Copied";
}

static void paste_clip(Workspace& ws) {
    if (ws.tabs.empty()) return;
    auto& tab = ws.current();
    if (char* clip = SDL_GetClipboardText()) {
        ws.delete_selection_if_any();
        nc_insert_text(tab.session, tab.row, tab.col, clip, &tab.row, &tab.col);
        tab.dirty = true;
        SDL_free(clip);
    }
}

static void select_all(Workspace& ws) {
    if (ws.tabs.empty()) return;
    auto& tab = ws.current();
    uint64_t total = nc_total_lines(tab.session);
    if (total == 0) return;
    char buf[4096]{};
    tab.sel_row = 0; tab.sel_col = 0;
    tab.row = (size_t)total - 1;
    tab.col = nc_get_line(tab.session, tab.row, buf, sizeof(buf));
    tab.has_sel = true;
}

int main(int argc, char** argv) {
    if (!SDL_Init(SDL_INIT_VIDEO)) return 1;
    SDL_GL_SetAttribute(SDL_GL_CONTEXT_MAJOR_VERSION, 3);
    SDL_GL_SetAttribute(SDL_GL_CONTEXT_MINOR_VERSION, 3);
    SDL_GL_SetAttribute(SDL_GL_CONTEXT_PROFILE_MASK, SDL_GL_CONTEXT_PROFILE_CORE);

    SDL_Window* win = SDL_CreateWindow("NodeCode", 1600, 960,
                                       SDL_WINDOW_OPENGL | SDL_WINDOW_RESIZABLE | SDL_WINDOW_HIGH_PIXEL_DENSITY);
    if (!win) return 1;
    SDL_GLContext gl = SDL_GL_CreateContext(win);
    SDL_GL_SetSwapInterval(1);

    int win_w = 1600, win_h = 960, pix_w = 1600, pix_h = 960;
    SDL_GetWindowSize(win, &win_w, &win_h);
    SDL_GetWindowSizeInPixels(win, &pix_w, &pix_h);
    float sx = win_w > 0 ? (float)pix_w / (float)win_w : 1.0f;

    GpuRenderer renderer;
    int font_px = (int)std::round(20.0f * sx);
    if (!renderer.init(pix_w, pix_h, font_px)) return 1;

    Workspace ws;
    ws.scan_files(".");
    ws.open_file(argc > 1 ? argv[1] : "CHANGELOG.md");
    SDL_StartTextInput(win);

    bool running = true;
    while (running) {
        SDL_GetWindowSize(win, &win_w, &win_h);
        SDL_GetWindowSizeInPixels(win, &pix_w, &pix_h);
        sx = win_w > 0 ? (float)pix_w / (float)win_w : 1.0f;
        float sy = win_h > 0 ? (float)pix_h / (float)win_h : 1.0f;

        int target_px = (int)std::round(20.0f * sx);
        if (target_px != font_px && target_px >= 12) {
            font_px = target_px;
            renderer.shutdown();
            renderer.init(pix_w, pix_h, font_px);
        }

        float tab_h = std::floor(renderer.lh() + 12.0f);
        float path_h = std::floor(renderer.lh() + 6.0f);
        size_t vis_rows = ws.minimap_rect.h > 12.0f ? (size_t)((ws.minimap_rect.h - 12.0f) / renderer.lh()) : 20;

        SDL_Event ev;
        while (SDL_PollEvent(&ev)) {
            if (ev.type == SDL_EVENT_QUIT) running = false;
            else if (ev.type == SDL_EVENT_MOUSE_BUTTON_UP && ev.button.button == SDL_BUTTON_LEFT) {
                ws.dragging_minimap = false;
                ws.dragging_editor = false;
            } else if (ev.type == SDL_EVENT_MOUSE_MOTION) {
                ws.mouse_x = ev.motion.x * sx;
                ws.mouse_y = ev.motion.y * sy;
                if (ws.dragging_minimap) ws.scrub_minimap(ws.mouse_y, vis_rows);
                else if (ws.dragging_editor && !ws.tabs.empty()) locate_cursor(renderer, ws, ws.mouse_x, ws.mouse_y, tab_h, path_h);
            } else if (ev.type == SDL_EVENT_MOUSE_WHEEL) {
                ws.ctx_target = ContextTarget::None;
                if (ws.show_sidebar && ws.sidebar_rect.contains(ws.mouse_x, ws.mouse_y)) {
                    if (ev.wheel.y > 0 && ws.tree_scroll > 0) ws.tree_scroll--;
                    else if (ev.wheel.y < 0 && ws.tree_scroll + 1 < ws.tree.size()) ws.tree_scroll++;
                } else if (!ws.tabs.empty()) {
                    auto& tab = ws.current();
                    uint64_t max_r = nc_total_lines(tab.session);
                    if (ev.wheel.y > 0) tab.row = tab.row > 3 ? tab.row - 3 : 0;
                    else if (ev.wheel.y < 0 && max_r > 0) tab.row = std::min<size_t>(tab.row + 3, max_r - 1);
                }
            } else if (ev.type == SDL_EVENT_MOUSE_BUTTON_DOWN && ev.button.button == SDL_BUTTON_RIGHT) {
                float mx = ev.button.x * sx, my = ev.button.y * sy;
                ws.ctx_x = mx; ws.ctx_y = my;
                if (ws.show_sidebar && ws.sidebar_rect.contains(mx, my)) {
                    if (my > tab_h) {
                        float row_h = renderer.lh() + 4.0f;
                        size_t idx = ws.tree_scroll + (size_t)((my - tab_h - 6.0f) / row_h);
                        if (idx < ws.tree.size()) ws.selected_tree_idx = idx;
                    }
                    ws.ctx_target = ContextTarget::Sidebar;
                } else if (ws.editor_rect.contains(mx, my) && !ws.show_stats) {
                    ws.ctx_target = ContextTarget::Editor;
                } else {
                    ws.ctx_target = ContextTarget::None;
                }
            } else if (ev.type == SDL_EVENT_MOUSE_BUTTON_DOWN && ev.button.button == SDL_BUTTON_LEFT) {
                float mx = ev.button.x * sx, my = ev.button.y * sy;
                if (ws.ctx_target != ContextTarget::None) {
                    if (ws.ctx_rect.contains(mx, my)) {
                        auto items = get_context_items(ws.ctx_target);
                        float row_h = std::floor(renderer.lh() + 8.0f);
                        size_t idx = (size_t)((my - ws.ctx_y - 3.0f) / row_h);
                        if (idx < items.size()) {
                            int act = items[idx].action_id;
                            ws.ctx_target = ContextTarget::None;
                            if (act == 1) ws.start_modal(FileModal::NewFile);
                            else if (act == 2) ws.start_modal(FileModal::NewDir);
                            else if (act == 3) ws.start_modal(FileModal::Rename);
                            else if (act == 4) ws.delete_selected_item();
                            else if (act == 10) copy_or_cut(ws, true);
                            else if (act == 11) copy_or_cut(ws, false);
                            else if (act == 12) paste_clip(ws);
                            else if (act == 13) select_all(ws);
                        }
                    } else {
                        ws.ctx_target = ContextTarget::None;
                    }
                    continue;
                }

                if (ws.show_sidebar && ws.btn_add.contains(mx, my)) ws.start_modal(FileModal::NewFile);
                else if (ws.btn_tree.contains(mx, my)) ws.show_sidebar = !ws.show_sidebar;
                else if (ws.btn_palette.contains(mx, my)) { ws.show_palette = !ws.show_palette; ws.palette_query.clear(); ws.palette_idx = 0; }
                else if (ws.btn_map.contains(mx, my)) ws.show_minimap = !ws.show_minimap;
                else if (ws.btn_term.contains(mx, my)) ws.term.open = !ws.term.open;
                else if (ws.btn_run.contains(mx, my)) ws.run_current();
                else if (ws.btn_save.contains(mx, my)) ws.save_current();
                else if (ws.btn_stats.contains(mx, my)) ws.show_stats = !ws.show_stats;
                else if (ws.show_sidebar && ws.sidebar_rect.contains(mx, my) && my > tab_h) {
                    float row_h = renderer.lh() + 4.0f;
                    size_t idx = ws.tree_scroll + (size_t)((my - tab_h - 6.0f) / row_h);
                    if (idx < ws.tree.size()) {
                        ws.selected_tree_idx = idx;
                        if (ws.tree[idx].is_dir) ws.toggle_dir(ws.tree[idx].full_path);
                        else ws.open_file(ws.tree[idx].full_path);
                    }
                } else {
                    for (size_t i = 0; i < ws.tabs.size() && i < 8; ++i) {
                        if (ws.tab_close_rects[i].contains(mx, my)) { ws.close_tab(i); break; }
                        if (ws.tab_rects[i].contains(mx, my)) { ws.active_tab = i; ws.show_stats = false; }
                    }
                    if (ws.show_stats) {
                        for (uint8_t i = 0; i < 4; ++i)
                            if (ws.period_cards[i].contains(mx, my)) ws.selected_period = i;
                    } else if (ws.show_minimap && ws.minimap_rect.contains(mx, my) && !ws.tabs.empty()) {
                        ws.dragging_minimap = true;
                        ws.scrub_minimap(my, vis_rows);
                    } else if (ws.editor_rect.contains(mx, my) && my > tab_h + path_h && !ws.tabs.empty()) {
                        ws.term.open = false;
                        locate_cursor(renderer, ws, mx, my, tab_h, path_h);
                        ws.current().clear_sel();
ws.current().has_sel = true;
ws.dragging_editor = true;
}
}
} else if (ev.type == SDL_EVENT_TEXT_INPUT) {
if (ws.file_modal != FileModal::None) {
for (unsigned char ch : std::string(ev.text.text))
if (ch >= 32 && ch < 127) ws.modal_input.push_back((char)ch);
} else if (ws.show_palette) {
for (unsigned char ch : std::string(ev.text.text))
if (ch >= 32 && ch < 127) { ws.palette_query.push_back((char)ch); ws.palette_idx = 0; }
} else if (ws.show_find) {
for (unsigned char ch : std::string(ev.text.text))
if (ch >= 32 && ch < 127) { ws.find_query.push_back((char)ch); ws.find_idx = 0; ws.update_search(false); }
} else if (ws.term.open) {
for (unsigned char ch : std::string(ev.text.text))
if (ch >= 32 && ch < 127 && ch != '`') ws.term.input.push_back((char)ch);
} else if (!ws.show_stats && !ws.tabs.empty()) {
ws.delete_selection_if_any();
auto& tab = ws.current();
for (unsigned char ch : std::string(ev.text.text))
if (ch >= 32 && ch < 127) { tab.col = nc_insert_char(tab.session, tab.row, tab.col, (uint32_t)ch); tab.dirty = true; }
}
} else if (ev.type == SDL_EVENT_KEY_DOWN) {
SDL_Keycode k = ev.key.key;
bool ctrl = (ev.key.mod & SDL_KMOD_CTRL) != 0;
bool shift = (ev.key.mod & SDL_KMOD_SHIFT) != 0;
if (ws.file_modal != FileModal::None) {
if (k == SDLK_ESCAPE) ws.file_modal = FileModal::None;
else if (k == SDLK_BACKSPACE && !ws.modal_input.empty()) ws.modal_input.pop_back();
else if (k == SDLK_RETURN) ws.submit_file_modal();
continue;
}
if (ws.show_palette) {
auto matches = ws.filtered_files();
if (k == SDLK_ESCAPE) ws.show_palette = false;
else if (k == SDLK_BACKSPACE && !ws.palette_query.empty()) { ws.palette_query.pop_back(); ws.palette_idx = 0; }
else if (k == SDLK_UP && ws.palette_idx > 0) ws.palette_idx--;
else if (k == SDLK_DOWN && ws.palette_idx + 1 < matches.size()) ws.palette_idx++;
else if (k == SDLK_RETURN && !matches.empty()) { ws.open_file(matches[ws.palette_idx].full_path); ws.show_palette = false; }
continue;
}
if (ws.show_find && !ctrl) {
if (k == SDLK_ESCAPE) { ws.show_find = false; ws.find_matches.clear(); continue; }
if (k == SDLK_BACKSPACE) { if (!ws.find_query.empty()) ws.find_query.pop_back(); ws.find_idx = 0; ws.update_search(false); continue; }
if (k == SDLK_RETURN) { ws.update_search(true); continue; }
}
if (ctrl && k == SDLK_GRAVE) { ws.term.open = !ws.term.open; continue; }
if (ws.term.open && !ctrl) {
if (k == SDLK_ESCAPE) { ws.term.open = false; continue; }
if (k == SDLK_BACKSPACE && !ws.term.input.empty()) { ws.term.input.pop_back(); continue; }
if (k == SDLK_UP && !ws.term.history.empty()) { ws.term.input = ws.term.history.back(); continue; }
if (k == SDLK_RETURN) {
std::string cmd = ws.term.input;
ws.term.input.clear();
ws.term.run_command(cmd);
ws.scan_files(".");
continue;
}
}
if (ctrl && k == SDLK_Q) running = false;
else if (ctrl && shift && k == SDLK_N) ws.start_modal(FileModal::NewDir);
else if (ctrl && k == SDLK_N) ws.start_modal(FileModal::NewFile);
else if (k == SDLK_F2) ws.start_modal(FileModal::Rename);
else if (ctrl && k == SDLK_P) { ws.show_palette = !ws.show_palette; ws.palette_query.clear(); ws.palette_idx = 0; }
else if (ctrl && k == SDLK_F) { ws.show_find = !ws.show_find; ws.find_query.clear(); ws.find_matches.clear(); }
else if (ctrl && k == SDLK_S) ws.save_current();
else if (ctrl && k == SDLK_T) ws.show_stats = !ws.show_stats;
else if (ctrl && k == SDLK_E) ws.show_sidebar = !ws.show_sidebar;
else if (ctrl && k == SDLK_M) ws.show_minimap = !ws.show_minimap;
else if (k == SDLK_F5) ws.run_current();
else if (k == SDLK_ESCAPE) { ws.ctx_target = ContextTarget::None; ws.term.open = false; ws.show_stats = false; ws.show_find = false; if (!ws.tabs.empty()) ws.current().clear_sel(); }
else if (!ws.show_stats && !ws.tabs.empty()) {
auto& tab = ws.current();
if (ctrl && k == SDLK_Z) { if (nc_undo(tab.session, tab.row, tab.col, &tab.row, &tab.col)) { tab.clear_sel(); tab.dirty = true; } }
else if (ctrl && k == SDLK_Y) { if (nc_redo(tab.session, tab.row, tab.col, &tab.row, &tab.col)) { tab.clear_sel(); tab.dirty = true; } }
else if (ctrl && k == SDLK_A) select_all(ws);
else if (ctrl && k == SDLK_C) copy_or_cut(ws, false);
else if (ctrl && k == SDLK_X) copy_or_cut(ws, true);
else if (ctrl && k == SDLK_V) paste_clip(ws);
else {
char buf[4096]{};
size_t cur_len = nc_get_line(tab.session, tab.row, buf, sizeof(buf));
if (k == SDLK_RETURN) { ws.delete_selection_if_any(); nc_insert_newline(tab.session, tab.row, tab.col, &tab.row, &tab.col); tab.dirty = true; }
else if (k == SDLK_BACKSPACE) {
if (tab.has_sel && (tab.sel_row != tab.row || tab.sel_col != tab.col)) ws.delete_selection_if_any();
else { nc_backspace(tab.session, tab.row, tab.col, &tab.row, &tab.col); tab.dirty = true; }
} else if (k == SDLK_TAB) {
ws.delete_selection_if_any();
for (int i = 0; i < 4; ++i) tab.col = nc_insert_char(tab.session, tab.row, tab.col, ' ');
tab.dirty = true;
} else if (k == SDLK_UP || k == SDLK_DOWN || k == SDLK_LEFT || k == SDLK_RIGHT) {
if (shift) tab.start_sel(); else tab.clear_sel();
if (k == SDLK_UP && tab.row > 0) { tab.row--; tab.col = std::min(tab.col, nc_get_line(tab.session, tab.row, buf, sizeof(buf))); }
else if (k == SDLK_DOWN && tab.row + 1 < nc_total_lines(tab.session)) { tab.row++; tab.col = std::min(tab.col, nc_get_line(tab.session, tab.row, buf, sizeof(buf))); }
else if (k == SDLK_LEFT && tab.col > 0) tab.col--;
else if (k == SDLK_RIGHT && tab.col < cur_len) tab.col++;
}
}
}
}
}
render_zed_ui(renderer, ws, pix_w, pix_h);
SDL_GL_SwapWindow(win);
}
for (auto& t : ws.tabs) nc_session_free(t.session);
renderer.shutdown();
SDL_GL_DestroyContext(gl);
SDL_DestroyWindow(win);
SDL_Quit();
return 0;
}
