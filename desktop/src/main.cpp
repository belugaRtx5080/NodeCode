#include "renderer.hpp"
#include "ui_layout.hpp"
#include <SDL3/SDL.h>
#include <cstdio>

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
    ws.open_file(argc > 1 ? argv[1] : "crates/nodecode-core/src/format.rs");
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

        size_t vis_rows = ws.minimap_rect.h > 12.0f ? (size_t)((ws.minimap_rect.h - 12.0f) / renderer.lh()) : 20;

        SDL_Event ev;
        while (SDL_PollEvent(&ev)) {
            if (ev.type == SDL_EVENT_QUIT) running = false;
            else if (ev.type == SDL_EVENT_MOUSE_BUTTON_UP && ev.button.button == SDL_BUTTON_LEFT) {
                ws.dragging_minimap = false;
            } else if (ev.type == SDL_EVENT_MOUSE_MOTION && ws.dragging_minimap) {
                ws.scrub_minimap(ev.motion.y * sy, vis_rows);
            } else if (ev.type == SDL_EVENT_MOUSE_WHEEL) {
                float mx, my; SDL_GetMouseState(&mx, &my); mx *= sx; my *= sy;
                if (ws.show_sidebar && ws.sidebar_rect.contains(mx, my)) {
                    if (ev.wheel.y > 0 && ws.tree_scroll > 0) ws.tree_scroll--;
                    else if (ev.wheel.y < 0 && ws.tree_scroll + 1 < ws.tree.size()) ws.tree_scroll++;
                } else if (!ws.tabs.empty()) {
                    auto& tab = ws.current();
                    uint64_t max_r = nc_total_lines(tab.session);
                    if (ev.wheel.y > 0) tab.row = tab.row > 3 ? tab.row - 3 : 0;
                    else if (ev.wheel.y < 0 && max_r > 0) tab.row = std::min<size_t>(tab.row + 3, max_r - 1);
                }
            } else if (ev.type == SDL_EVENT_MOUSE_BUTTON_DOWN && ev.button.button == SDL_BUTTON_LEFT) {
                float mx = ev.button.x * sx, my = ev.button.y * sy;
                float tab_h = std::floor(renderer.lh() + 12.0f);
                float path_h = std::floor(renderer.lh() + 6.0f);

                if (ws.btn_tree.contains(mx, my)) ws.show_sidebar = !ws.show_sidebar;
                else if (ws.btn_palette.contains(mx, my)) { ws.show_palette = !ws.show_palette; ws.palette_query.clear(); ws.palette_idx = 0; }
                else if (ws.btn_map.contains(mx, my)) ws.show_minimap = !ws.show_minimap;
                else if (ws.btn_run.contains(mx, my)) ws.run_current();
                else if (ws.btn_save.contains(mx, my)) ws.save_current();
                else if (ws.btn_stats.contains(mx, my)) ws.show_stats = !ws.show_stats;
                else if (ws.show_sidebar && ws.sidebar_rect.contains(mx, my) && my > tab_h) {
                    float row_h = renderer.lh() + 4.0f;
                    size_t idx = ws.tree_scroll + (size_t)((my - tab_h - 6.0f) / row_h);
                    if (idx < ws.tree.size()) {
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
                        auto& tab = ws.current();
                        size_t r_idx = tab.scroll_y + (size_t)((my - tab_h - path_h - 8.0f) / renderer.lh());
                        if (r_idx < nc_total_lines(tab.session)) {
                            tab.row = r_idx;
                            float code_x = ws.editor_rect.x + std::floor(renderer.cw() * 6.5f) + 16.0f;
                            char buf[4096]{};
                            size_t len = nc_get_line(tab.session, tab.row, buf, sizeof(buf));
                            size_t c = mx > code_x ? (size_t)((mx - code_x) / renderer.cw()) : 0;
                            tab.col = std::min(c, len);
                        }
                    }
                }
            } else if (ev.type == SDL_EVENT_TEXT_INPUT) {
                if (ws.show_palette) {
                    for (unsigned char ch : std::string(ev.text.text))
                        if (ch >= 32 && ch < 127) { ws.palette_query.push_back((char)ch); ws.palette_idx = 0; }
                } else if (!ws.show_stats && !ws.tabs.empty()) {
                    auto& tab = ws.current();
                    for (unsigned char ch : std::string(ev.text.text))
                        if (ch >= 32 && ch < 127) { tab.col = nc_insert_char(tab.session, tab.row, tab.col, (uint32_t)ch); tab.dirty = true; }
                }
            } else if (ev.type == SDL_EVENT_KEY_DOWN) {
                SDL_Keycode k = ev.key.key;
                bool ctrl = (ev.key.mod & SDL_KMOD_CTRL) != 0;
                if (ws.show_palette) {
                    auto matches = ws.filtered_files();
                    if (k == SDLK_ESCAPE) ws.show_palette = false;
                    else if (k == SDLK_BACKSPACE && !ws.palette_query.empty()) { ws.palette_query.pop_back(); ws.palette_idx = 0; }
                    else if (k == SDLK_UP && ws.palette_idx > 0) ws.palette_idx--;
                    else if (k == SDLK_DOWN && ws.palette_idx + 1 < matches.size()) ws.palette_idx++;
                    else if (k == SDLK_RETURN && !matches.empty()) {
                        ws.open_file(matches[ws.palette_idx].full_path);
                        ws.show_palette = false;
                    }
                    continue;
                }
                if (ctrl && k == SDLK_Q) running = false;
                else if (ctrl && k == SDLK_P) { ws.show_palette = !ws.show_palette; ws.palette_query.clear(); ws.palette_idx = 0; }
                else if (ctrl && k == SDLK_S) ws.save_current();
                else if (ctrl && k == SDLK_T) ws.show_stats = !ws.show_stats;
                else if (ctrl && k == SDLK_E) ws.show_sidebar = !ws.show_sidebar;
                else if (ctrl && k == SDLK_M) ws.show_minimap = !ws.show_minimap;
                else if (k == SDLK_F5) ws.run_current();
                else if (k == SDLK_ESCAPE) { ws.show_runner = false; ws.show_stats = false; }
                else if (!ws.show_stats && !ws.tabs.empty()) {
                    auto& tab = ws.current();
                    char buf[4096]{};
                    size_t cur_len = nc_get_line(tab.session, tab.row, buf, sizeof(buf));
                    if (k == SDLK_RETURN) { nc_insert_newline(tab.session, tab.row, tab.col, &tab.row, &tab.col); tab.dirty = true; }
                    else if (k == SDLK_BACKSPACE) { nc_backspace(tab.session, tab.row, tab.col, &tab.row, &tab.col); tab.dirty = true; }
                    else if (k == SDLK_TAB) { for (int i = 0; i < 4; ++i) tab.col = nc_insert_char(tab.session, tab.row, tab.col, ' '); tab.dirty = true; }
                    else if (k == SDLK_UP && tab.row > 0) { tab.row--; tab.col = std::min(tab.col, nc_get_line(tab.session, tab.row, buf, sizeof(buf))); }
                    else if (k == SDLK_DOWN && tab.row + 1 < nc_total_lines(tab.session)) { tab.row++; tab.col = std::min(tab.col, nc_get_line(tab.session, tab.row, buf, sizeof(buf))); }
                    else if (k == SDLK_LEFT && tab.col > 0) tab.col--;
                    else if (k == SDLK_RIGHT && tab.col < cur_len) tab.col++;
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
