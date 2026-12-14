#pragma once
#include "git_status.hpp"
#include "nodecode.h"
#include <algorithm>
#include <cstdio>
#include <filesystem>
#include <fstream>
#include <set>
#include <string>
#include <utility>
#include <vector>

namespace fs = std::filesystem;

enum class FileModal { None, NewFile, NewDir, Rename };
enum class ContextTarget { None, Sidebar, Editor };

struct FileItem { std::string name, full_path; bool is_dir; int depth; };
struct TabEntry {
    std::string title, path;
    NcSession* session = nullptr;
    size_t row = 0, col = 0, scroll_y = 0;
    size_t sel_row = 0, sel_col = 0;
    bool has_sel = false;
    float smooth_scroll = 0.0f;
    bool dirty = false;

    void clear_sel() { has_sel = false; sel_row = row; sel_col = col; }
    void start_sel() { if (!has_sel) { sel_row = row; sel_col = col; has_sel = true; } }
    std::pair<std::pair<size_t, size_t>, std::pair<size_t, size_t>> ordered_sel() const {
        auto a = std::make_pair(sel_row, sel_col);
        auto b = std::make_pair(row, col);
        return (a <= b) ? std::make_pair(a, b) : std::make_pair(b, a);
    }
};
struct RectF {
    float x = 0, y = 0, w = 0, h = 0;
    bool contains(float px, float py) const { return w > 0 && h > 0 && px >= x && px <= x + w && py >= y && py <= y + h; }
};

class Workspace {
public:
    std::vector<FileItem> tree;
    std::set<std::string> collapsed_dirs;
    GitInfo git;
    std::vector<TabEntry> tabs;
    size_t active_tab = 0, tree_scroll = 0, selected_tree_idx = 0;
    bool show_sidebar = true, show_minimap = true, show_stats = false, show_runner = false;
    bool show_palette = false, show_find = false;
    FileModal file_modal = FileModal::None;
    ContextTarget ctx_target = ContextTarget::None;
    float ctx_x = 0, ctx_y = 0, mouse_x = 0, mouse_y = 0;
    RectF ctx_rect{};

    std::string modal_input, palette_query, find_query;
    bool dragging_minimap = false, dragging_editor = false;
    size_t palette_idx = 0, find_idx = 0;
    std::vector<NcSearchMatch> find_matches;
    uint8_t selected_period = 3;
    std::string runner_output, status_text = "Ready";

    RectF btn_tree{}, btn_map{}, btn_run{}, btn_save{}, btn_stats{}, btn_palette{}, btn_add{};
    RectF sidebar_rect{}, editor_rect{}, minimap_rect{}, tab_rects[8]{}, tab_close_rects[8]{}, period_cards[4]{};

    void scan_files(const fs::path& dir = ".", int depth = 0) {
        if (depth == 0) {
            tree.clear();
            git = query_git_info();
        }
        if (depth > 4 || !fs::exists(dir)) return;
        std::vector<fs::directory_entry> items;
        for (const auto& e : fs::directory_iterator(dir)) {
            std::string n = e.path().filename().string();
            if (n[0] == '.' && n != ".gitignore") continue;
            if (e.is_directory() && (n == "target" || n == "build" || n == "node_modules")) continue;
            items.push_back(e);
        }
        std::sort(items.begin(), items.end(), [](const auto& a, const auto& b) {
            if (a.is_directory() != b.is_directory()) return a.is_directory() > b.is_directory();
            return a.path().filename() < b.path().filename();
        });
        for (const auto& e : items) {
            std::string n = e.path().filename().string();
            std::string clean = e.path().lexically_normal().string();
            bool is_dir = e.is_directory();
            tree.push_back({n, clean, is_dir, depth});
            if (is_dir && !collapsed_dirs.contains(clean)) scan_files(e.path(), depth + 1);
        }
        if (selected_tree_idx >= tree.size() && !tree.empty()) selected_tree_idx = tree.size() - 1;
    }

    void toggle_dir(const std::string& path) {
        if (collapsed_dirs.contains(path)) collapsed_dirs.erase(path);
        else collapsed_dirs.insert(path);
        scan_files(".");
    }

    void start_modal(FileModal mode) {
        ctx_target = ContextTarget::None;
        file_modal = mode;
        modal_input.clear();
        if (mode == FileModal::Rename && selected_tree_idx < tree.size()) {
            modal_input = tree[selected_tree_idx].full_path;
        }
    }

    void submit_file_modal() {
        FileModal mode = file_modal;
        file_modal = FileModal::None;
        if (modal_input.empty()) return;
        std::error_code ec;

        if (mode == FileModal::NewFile) {
            fs::path p(modal_input);
            if (p.has_parent_path()) fs::create_directories(p.parent_path(), ec);
            if (!fs::exists(p)) { std::ofstream ofs(p); }
            scan_files(".");
            open_file(p.lexically_normal().string());
            status_text = "Created " + modal_input;
        } else if (mode == FileModal::NewDir) {
            fs::create_directories(modal_input, ec);
            scan_files(".");
            status_text = "Created folder " + modal_input;
        } else if (mode == FileModal::Rename && selected_tree_idx < tree.size()) {
            std::string old_p = tree[selected_tree_idx].full_path;
            fs::rename(old_p, modal_input, ec);
            if (!ec) {
                for (auto& t : tabs) {
                    if (t.path == old_p) {
                        t.path = fs::path(modal_input).lexically_normal().string();
                        t.title = fs::path(modal_input).filename().string();
                    }
                }
                scan_files(".");
                status_text = "Renamed to " + modal_input;
            }
        }
    }

    void delete_selected_item() {
        ctx_target = ContextTarget::None;
        if (selected_tree_idx >= tree.size()) return;
        std::string target = tree[selected_tree_idx].full_path;
        std::error_code ec;
        if (fs::remove_all(target, ec) > 0) {
            for (size_t i = 0; i < tabs.size(); ++i) {
                if (tabs[i].path == target) { close_tab(i); break; }
            }
            scan_files(".");
            status_text = "Deleted " + target;
        }
    }

    void open_file(const std::string& path) {
        for (size_t i = 0; i < tabs.size(); ++i) {
            if (tabs[i].path == path) { active_tab = i; show_stats = false; return; }
        }
        tabs.push_back({fs::path(path).filename().string(), path, nc_session_new(path.c_str()), 0, 0, 0, 0, 0, false, 0.0f, false});
        active_tab = tabs.size() - 1;
        show_stats = false;
        find_matches.clear();
        status_text = path;
    }

    void close_tab(size_t idx) {
        if (tabs.size() <= 1 || idx >= tabs.size()) return;
        nc_session_free(tabs[idx].session);
        tabs.erase(tabs.begin() + idx);
        if (active_tab >= tabs.size()) active_tab = tabs.size() - 1;
    }

    TabEntry& current() { return tabs[active_tab]; }

    void update_search(bool jump_next = false) {
        find_matches.clear();
        if (tabs.empty() || find_query.empty()) return;
        NcSearchMatch buf[1024];
        size_t n = nc_find_all(current().session, find_query.c_str(), buf, 1024);
        find_matches.assign(buf, buf + n);
        if (find_matches.empty()) return;
        if (jump_next) find_idx = (find_idx + 1) % find_matches.size();
        else if (find_idx >= find_matches.size()) find_idx = 0;
        current().row = find_matches[find_idx].row;
        current().col = find_matches[find_idx].col;
        current().clear_sel();
    }

    void delete_selection_if_any() {
        if (tabs.empty()) return;
        auto& tab = current();
        if (!tab.has_sel) return;
        if (tab.sel_row != tab.row || tab.sel_col != tab.col) {
            nc_delete_range(tab.session, tab.sel_row, tab.sel_col, tab.row, tab.col, &tab.row, &tab.col);
            tab.dirty = true;
        }
        tab.clear_sel();
    }

    void scrub_minimap(float mouse_y, size_t vis_rows) {
        if (tabs.empty() || minimap_rect.h <= 12.0f) return;
        auto& tab = current();
        uint64_t total = nc_total_lines(tab.session);
        if (total == 0) return;
        float ratio = std::clamp((mouse_y - minimap_rect.y - 6.0f) / (minimap_rect.h - 12.0f), 0.0f, 1.0f);
        size_t max_scroll = total > vis_rows ? (size_t)total - vis_rows : 0;
        tab.scroll_y = (size_t)(ratio * (float)max_scroll);
        tab.row = std::min<size_t>((size_t)(ratio * (float)(total - 1)), (size_t)total - 1);
        tab.col = 0;
        tab.clear_sel();
    }

    std::string breadcrumb() const {
        if (tabs.empty()) return "";
        std::string out;
        for (char c : tabs[active_tab].path) {
            if (c == '/') out += "  >  ";
            else out += c;
        }
        return out;
    }

    std::string language_label() const {
        if (tabs.empty()) return "Plain Text";
        const auto& p = tabs[active_tab].path;
        if (p.ends_with(".rs")) return "Rust";
        if (p.ends_with(".cpp") || p.ends_with(".hpp")) return "C++20";
        if (p.ends_with(".c") || p.ends_with(".h")) return "C";
        if (p.ends_with(".toml")) return "TOML";
        if (p.ends_with(".md")) return "Markdown";
        return "Text";
    }

    std::vector<FileItem> filtered_files() const {
        std::vector<FileItem> res;
        for (const auto& f : tree) {
            if (!f.is_dir && (palette_query.empty() || f.full_path.find(palette_query) != std::string::npos))
                res.push_back(f);
        }
        return res;
    }

    void save_current() {
        if (tabs.empty()) return;
        nc_save(current().session);
        current().dirty = false;
        git = query_git_info();
        status_text = "Saved";
    }

    void run_current() {
        if (tabs.empty()) return;
        save_current();
        std::string p = current().path, cmd;
        if (p.ends_with(".rs")) cmd = fs::exists("Cargo.toml") ? "cargo run 2>&1" : ("rustc '" + p + "' -o /tmp/nc_bin && /tmp/nc_bin 2>&1");
        else if (p.ends_with(".cpp")) cmd = "g++ -std=c++20 -O2 '" + p + "' -o /tmp/nc_cpp && /tmp/nc_cpp 2>&1";
 else if (p.ends_with(".c")) cmd = "gcc -O2 '" + p + "' -o /tmp/nc_c && /tmp/nc_c 2>&1";
else if (p.ends_with(".py")) cmd = "python3 '" + p + "' 2>&1";
else { runner_output = "No runner for " + p; show_runner = true; return; }
runner_output.clear();
if (FILE* pipe = popen(cmd.c_str(), "r")) {
char buf[256];
while (fgets(buf, sizeof(buf), pipe)) runner_output += buf;
pclose(pipe);
}
if (runner_output.empty()) runner_output = "(Exited with 0 output)";
show_runner = true;
}
};
