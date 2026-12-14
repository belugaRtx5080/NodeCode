#pragma once
#include "renderer.hpp"
#include "theme.hpp"
#include <cstdio>
#include <filesystem>
#include <string>
#include <vector>

namespace fs = std::filesystem;

struct TerminalDrawer {
    bool open = false;
    std::string cwd = ".";
    std::string input;
    std::vector<std::string> history;
    std::vector<std::string> lines = {
        "NodeCode Integrated Shell  (Type any command and press Enter | Esc to close)"
    };

    void run_command(const std::string& raw) {
        if (raw.empty()) return;
        history.push_back(raw);
        lines.push_back("$ " + raw);

        if (raw == "clear") {
            lines.clear();
            return;
        }
        if (raw.rfind("cd ", 0) == 0 || raw == "cd") {
            std::string target = raw == "cd" ? std::getenv("HOME") : raw.substr(3);
            std::error_code ec;
            fs::path next = fs::weakly_canonical(fs::path(cwd) / target, ec);
            if (!ec && fs::is_directory(next)) {
                cwd = next.string();
            } else {
                lines.push_back("cd: no such directory: " + target);
            }
            return;
        }

        std::string full_cmd = "cd '" + cwd + "' && " + raw + " 2>&1";
        if (FILE* pipe = popen(full_cmd.c_str(), "r")) {
            char buf[512];
            while (fgets(buf, sizeof(buf), pipe)) {
                std::string l(buf);
                while (!l.empty() && (l.back() == '\n' || l.back() == '\r')) l.pop_back();
                lines.push_back(l);
            }
            pclose(pipe);
        }
        if (lines.size() > 300) {
            lines.erase(lines.begin(), lines.begin() + (lines.size() - 300));
        }
    }

    void render(GpuRenderer& r, float x, float y, float w, float h) {
        using namespace Zed;
        r.rect(x, y, w, h, BG_SIDEBAR);
        r.rect(x, y, w, 1.0f, BORDER);
        r.text(x + 14.0f, y + 6.0f, "TERMINAL  (" + cwd + ")", TEXT_DIM);

        float prompt_h = r.lh() + 8.0f;
        float out_h = h - prompt_h - r.lh() - 10.0f;
        size_t max_rows = out_h > 0 ? (size_t)(out_h / r.lh()) : 0;
        size_t start = lines.size() > max_rows ? lines.size() - max_rows : 0;

        for (size_t i = 0; start + i < lines.size(); ++i) {
            const auto& l = lines[start + i];
            float ry = y + r.lh() + 10.0f + (float)i * r.lh();
            r.text(x + 14.0f, ry, l, l.rfind("$ ", 0) == 0 ? BLUE : TEXT_MAIN);
        }

        float py = y + h - prompt_h;
        r.rect(x, py, w, 1.0f, BORDER);
        r.text(x + 14.0f, py + 4.0f, "$ " + input + "_", TEXT_MAIN);
    }
};
