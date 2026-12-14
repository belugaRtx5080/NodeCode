#pragma once
#include "nodecode.h"
#include <cstdio>
#include <filesystem>
#include <string>
#include <vector>
#include <algorithm>

namespace fs = std::filesystem;

struct FileItem {
    std::string name;
    std::string full_path;
    bool is_dir;
    int depth;
};

struct TabEntry {
    std::string title;
    std::string path;
    NcSession* session = nullptr;
    size_t row = 0;
    size_t col = 0;
    size_t scroll_y = 0;
};

struct RectF {
    float x = 0, y = 0, w = 0, h = 0;
    bool contains(float px, float py) const {
        return w > 0 && h > 0 && px >= x && px <= x + w && py >= y && py <= y + h;
    }
};

class Workspace {
public:
    std::vector<FileItem> tree;
    std::vector<TabEntry> tabs;
    size_t active_tab = 0;
    size_t tree_scroll = 0;
    bool show_sidebar = true;
    bool show_stats = false;
    uint8_t selected_period = 3;
    std::string runner_output;
    bool show_runner = false;
    std::string status_text = "Ready";

    // Hitboxes
    RectF btn_toggle_tree{};
    RectF btn_run{};
    RectF btn_save{};
    RectF btn_stats{};
    RectF sidebar_rect{};
    RectF editor_rect{};
    RectF tab_rects[8]{};
    RectF period_cards[4]{};

    void scan_files(const fs::path& dir = ".", int depth = 0) {
        if (depth == 0) tree.clear();
        if (depth > 3 || !fs::exists(dir)) return;

        std::vector<fs::directory_entry> items;
        for (const auto& entry : fs::directory_iterator(dir)) {
            std::string name = entry.path().filename().string();
            if (name[0] == '.' && name != ".gitignore") continue;
            if (entry.is_directory() && (name == "target" || name == "build" || name == "node_modules")) continue;
            items.push_back(entry);
        }
        std::sort(items.begin(), items.end(), [](const auto& a, const auto& b) {
            if (a.is_directory() != b.is_directory()) return a.is_directory() > b.is_directory();
            return a.path().filename() < b.path().filename();
        });

        for (const auto& entry : items) {
            std::string name = entry.path().filename().string();
            std::string clean = entry.path().lexically_normal().string();
            tree.push_back({name, clean, entry.is_directory(), depth});
            if (entry.is_directory()) scan_files(entry.path(), depth + 1);
        }
    }

    void open_file(const std::string& path) {
        for (size_t i = 0; i < tabs.size(); ++i) {
            if (tabs[i].path == path) {
                active_tab = i;
                show_stats = false;
                return;
            }
        }
        std::string title = fs::path(path).filename().string();
        NcSession* s = nc_session_new(path.c_str());
        tabs.push_back({title, path, s, 0, 0, 0});
        active_tab = tabs.size() - 1;
        show_stats = false;
        status_text = "Opened " + path;
    }

    TabEntry& current() { return tabs[active_tab]; }

    void save_current() {
        if (tabs.empty()) return;
        nc_save(current().session);
        status_text = "Saved " + current().title;
    }

    void run_current() {
        if (tabs.empty()) return;
        save_current();
        std::string p = current().path;
        std::string cmd;
        if (p.ends_with(".rs")) cmd = fs::exists("Cargo.toml") ? "cargo run 2>&1" : ("rustc '" + p + "' -o /tmp/nc_bin && /tmp/nc_bin 2>&1");
        else if (p.ends_with(".cpp")) cmd = "g++ -std=c++20 -O2 '" + p + "' -o /tmp/nc_cpp && /tmp/nc_cpp 2>&1";
        else if (p.ends_with(".c")) cmd = "gcc -O2 '" + p + "' -o /tmp/nc_c && /tmp/nc_c 2>&1";
        else if (p.ends_with(".py")) cmd = "python3 '" + p + "' 2>&1";
        else { runner_output = "No runner configured for " + p; show_runner = true; return; }

        runner_output.clear();
        FILE* pipe = popen(cmd.c_str(), "r");
        if (pipe) {
            char buf[256];
            while (fgets(buf, sizeof(buf), pipe)) runner_output += buf;
            pclose(pipe);
        }
        if (runner_output.empty()) runner_output = "(Exited cleanly with no output)";
        show_runner = true;
    }
};
