#include "renderer.hpp"
#include "ui_layout.hpp"
#include <SDL3/SDL.h>

int main(int argc, char** argv) {
    // Force native Wayland on Hyprland (prevents XWayland blurry upscaling)
    SDL_SetHint(SDL_HINT_VIDEO_DRIVER, "wayland,x11");
    if (!SDL_Init(SDL_INIT_VIDEO)) return 1;

    SDL_GL_SetAttribute(SDL_GL_CONTEXT_MAJOR_VERSION, 3);
    SDL_GL_SetAttribute(SDL_GL_CONTEXT_MINOR_VERSION, 3);
    SDL_GL_SetAttribute(SDL_GL_CONTEXT_PROFILE_MASK, SDL_GL_CONTEXT_PROFILE_CORE);

    SDL_Window* win = SDL_CreateWindow("NodeCode v0.1.3", 1440, 900,
                                       SDL_WINDOW_OPENGL | SDL_WINDOW_RESIZABLE | SDL_WINDOW_HIGH_PIXEL_DENSITY);
    if (!win) return 1;
    SDL_GLContext gl = SDL_GL_CreateContext(win);
    SDL_GL_SetSwapInterval(1); // Native 280Hz VSync

    float density = SDL_GetWindowPixelDensity(win);
    if (density <= 0.0f) density = 1.0f;

    int init_w = 1440, init_h = 900;
    SDL_GetWindowSizeInPixels(win, &init_w, &init_h);

    GpuRenderer renderer;
    if (!renderer.init(init_w, init_h, (int)std::round(16.0f * density))) return 1;

    Workspace ws;
    ws.scan_files(".");
    ws.open_file(argc > 1 ? argv[1] : "crates/nodecode-core/src/format.rs");
    SDL_StartTextInput(win);

    bool running = true;
    while (running) {
        density = SDL_GetWindowPixelDensity(win);
        if (density <= 0.0f) density = 1.0f;

        SDL_Event ev;
        while (SDL_PollEvent(&ev)) {
            if (ev.type == SDL_EVENT_QUIT) running = false;
            else if (ev.type == SDL_EVENT_MOUSE_WHEEL) {
                float mx, my;
                SDL_GetMouseState(&mx, &my);
                mx *= density;
                my *= density;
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
                float mx = ev.button.x * density;
                float my = ev.button.y * density;
                float tab_h = std::floor(renderer.line_height() + 14.0f);

                if (ws.btn_toggle_tree.contains(mx, my)) ws.show_sidebar = !ws.show_sidebar;
                else if (ws.btn_run.contains(mx, my)) ws.run_current();
                else if (ws.btn_save.contains(mx, my)) ws.save_current();
                else if (ws.btn_stats.contains(mx, my)) ws.show_stats = !ws.show_stats;
                else if (ws.show_sidebar && ws.sidebar_rect.contains(mx, my) && my > tab_h) {
                    float row_h = renderer.line_height() + 4.0f;
                    size_t idx = ws.tree_scroll + (size_t)((my - tab_h - 6.0f) / row_h);
                    if (idx < ws.tree.size() && !ws.tree[idx].is_dir) ws.open_file(ws.tree[idx].full_path);
                } else {
                    for (size_t i = 0; i < ws.tabs.size() && i < 8; ++i) {
                        if (ws.tab_rects[i].contains(mx, my)) {
                            ws.active_tab = i;
                            ws.show_stats = false;
                        }
                    }
                    if (!ws.show_stats && ws.editor_rect.contains(mx, my) && !ws.tabs.empty()) {
                        auto& tab = ws.current();
                        size_t r_idx = tab.scroll_y + (size_t)((my - tab_h - 10.0f) / renderer.line_height());
                        if (r_idx < nc_total_lines(tab.session)) {
                            tab.row = r_idx;
                            float code_x = ws.editor_rect.x + std::floor(renderer.cell_width() * 6.5f) + 14.0f;
                            char buf[4096]{};
                            size_t len = nc_get_line(tab.session, tab.row, buf, sizeof(buf));
                            size_t c = mx > code_x ? (size_t)((mx - code_x) / renderer.cell_width()) : 0;
                            tab.col = std::min(c, len);
                        }
                    }
                }
            } else if (ev.type == SDL_EVENT_TEXT_INPUT && !ws.show_stats && !ws.tabs.empty()) {
                auto& tab = ws.current();
                for (unsigned char ch : std::string(ev.text.text)) {
                    if (ch >= 32 && ch < 127)
                        tab.col = nc_insert_char(tab.session, tab.row, tab.col, (uint32_t)ch);
                }
            } else if (ev.type == SDL_EVENT_KEY_DOWN && !ws.tabs.empty()) {
                SDL_Keycode k = ev.key.key;
                bool ctrl = (ev.key.mod & SDL_KMOD_CTRL) != 0;
                auto& tab = ws.current();
                if (ctrl && k == SDLK_Q) running = false;
                else if (ctrl && k == SDLK_S) ws.save_current();
                else if (ctrl && k == SDLK_T) ws.show_stats = !ws.show_stats;
                else if (ctrl && k == SDLK_E) ws.show_sidebar = !ws.show_sidebar;
                else if (k == SDLK_F5) ws.run_current();
                else if (k == SDLK_ESCAPE) { ws.show_runner = false; ws.show_stats = false; }
                else if (!ws.show_stats) {
                    char buf[4096]{};
                    size_t cur_len = nc_get_line(tab.session, tab.row, buf, sizeof(buf));
                    if (k == SDLK_RETURN) nc_insert_newline(tab.session, tab.row, tab.col, &tab.row, &tab.col);
                    else if (k == SDLK_BACKSPACE) nc_backspace(tab.session, tab.row, tab.col, &tab.row, &tab.col);
                    else if (k == SDLK_TAB) {
                        for (int i = 0; i < 4; ++i) tab.col = nc_insert_char(tab.session, tab.row, tab.col, ' ');
                    } else if (k == SDLK_UP && tab.row > 0) {
                        tab.row--;
                        tab.col = std::min(tab.col, nc_get_line(tab.session, tab.row, buf, sizeof(buf)));
                    } else if (k == SDLK_DOWN && tab.row + 1 < nc_total_lines(tab.session)) {
                        tab.row++;
                        tab.col = std::min(tab.col, nc_get_line(tab.session, tab.row, buf, sizeof(buf)));
                    } else if (k == SDLK_LEFT && tab.col > 0) tab.col--;
                    else if (k == SDLK_RIGHT && tab.col < cur_len) tab.col++;
                }
            }
        }

        int w = 1440, h = 900;
        SDL_GetWindowSizeInPixels(win, &w, &h);
        render_zed_ui(renderer, ws, w, h);
        SDL_GL_SwapWindow(win);
    }

    for (auto& t : ws.tabs) nc_session_free(t.session);
    renderer.shutdown();
    SDL_GL_DestroyContext(gl);
    SDL_DestroyWindow(win);
    SDL_Quit();
    return 0;
}
