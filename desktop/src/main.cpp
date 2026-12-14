#include "renderer.hpp"
#include "ui_layout.hpp"
#include <SDL3/SDL.h>

int main(int argc, char** argv) {
    if (!SDL_Init(SDL_INIT_VIDEO)) return 1;

    SDL_GL_SetAttribute(SDL_GL_CONTEXT_MAJOR_VERSION, 3);
    SDL_GL_SetAttribute(SDL_GL_CONTEXT_MINOR_VERSION, 3);
    SDL_GL_SetAttribute(SDL_GL_CONTEXT_PROFILE_MASK, SDL_GL_CONTEXT_PROFILE_CORE);

    SDL_Window* win = SDL_CreateWindow("NodeCode v0.1.0 [GPU Native]", 1280, 800,
                                       SDL_WINDOW_OPENGL | SDL_WINDOW_RESIZABLE);
    if (!win) return 1;
    SDL_GLContext gl = SDL_GL_CreateContext(win);
    SDL_GL_SetSwapInterval(1); // VSync (280 Hz on your monitor)

    GpuRenderer renderer;
    if (!renderer.init(1280, 800, 18)) return 1;

    DesktopState st;
    if (argc > 1) st.file_path = argv[1];
    st.session = nc_session_new(st.file_path.c_str());
    SDL_StartTextInput(win);

    bool running = true;
    while (running) {
        SDL_Event ev;
        while (SDL_PollEvent(&ev)) {
            if (ev.type == SDL_EVENT_QUIT) running = false;
            else if (ev.type == SDL_EVENT_MOUSE_BUTTON_DOWN && ev.button.button == SDL_BUTTON_LEFT) {
                float mx = ev.button.x, my = ev.button.y;
                if (st.btn_quit.contains(mx, my)) running = false;
                else if (st.btn_stats.contains(mx, my)) st.show_stats = !st.show_stats;
                else if (st.btn_save.contains(mx, my)) {
                    nc_save(st.session);
                    st.status = "Saved & logged stats to disk!";
                } else if (st.show_stats) {
                    for (uint8_t i = 0; i < 4; ++i)
                        if (st.period_cards[i].contains(mx, my)) st.selected_period = i;
                } else if (st.editor_rect.contains(mx, my)) {
                    size_t clicked_r = st.scroll_y + (size_t)((my - st.editor_rect.y - 8.0f) / renderer.line_height());
                    uint64_t max_r = nc_total_lines(st.session);
                    if (clicked_r < max_r) {
                        st.row = clicked_r;
                        float code_x = st.editor_rect.x + 10.0f + 7.0f * renderer.cell_width();
                        char buf[4096]{};
                        size_t len = nc_get_line(st.session, st.row, buf, sizeof(buf));
                        size_t c = mx > code_x ? (size_t)((mx - code_x) / renderer.cell_width()) : 0;
                        st.col = c < len ? c : len;
                    }
                }
            } else if (ev.type == SDL_EVENT_TEXT_INPUT && !st.show_stats) {
                for (unsigned char ch : std::string(ev.text.text)) {
                    if (ch >= 32 && ch < 127)
                        st.col = nc_insert_char(st.session, st.row, st.col, (uint32_t)ch);
                }
            } else if (ev.type == SDL_EVENT_KEY_DOWN) {
                SDL_Keycode k = ev.key.key;
                bool ctrl = (ev.key.mod & SDL_KMOD_CTRL) != 0;
                if (ctrl && k == SDLK_Q) running = false;
                else if (ctrl && k == SDLK_S) {
                    nc_save(st.session);
                    st.status = "Saved & logged stats to disk!";
                } else if (ctrl && k == SDLK_T) st.show_stats = !st.show_stats;
                else if (!st.show_stats) {
                    char buf[4096]{};
                    size_t cur_len = nc_get_line(st.session, st.row, buf, sizeof(buf));
                    if (k == SDLK_RETURN) nc_insert_newline(st.session, st.row, st.col, &st.row, &st.col);
                    else if (k == SDLK_BACKSPACE) nc_backspace(st.session, st.row, st.col, &st.row, &st.col);
                    else if (k == SDLK_UP && st.row > 0) {
                        st.row--;
                        size_t l = nc_get_line(st.session, st.row, buf, sizeof(buf));
                        if (st.col > l) st.col = l;
                    } else if (k == SDLK_DOWN && st.row + 1 < nc_total_lines(st.session)) {
                        st.row++;
size_t l = nc_get_line(st.session, st.row, buf, sizeof(buf));
if (st.col > l) st.col = l;
} else if (k == SDLK_LEFT && st.col > 0) st.col--;
else if (k == SDLK_RIGHT && st.col < cur_len) st.col++;
}
}
}
int w = 1280, h = 800;
SDL_GetWindowSizeInPixels(win, &w, &h);
render_desktop(renderer, st, w, h);
SDL_GL_SwapWindow(win);
}
nc_session_free(st.session);
renderer.shutdown();
SDL_GL_DestroyContext(gl);
SDL_DestroyWindow(win);
SDL_Quit();
return 0;
}
