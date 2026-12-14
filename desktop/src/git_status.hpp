#pragma once
#include <cstdio>
#include <filesystem>
#include <string>
#include <unordered_map>

namespace fs = std::filesystem;

struct GitInfo {
    std::string branch;
    std::unordered_map<std::string, char> file_badges;
};

inline GitInfo query_git_info() {
    GitInfo info;
    if (!fs::exists(".git")) return info;

    if (FILE* p = popen("git branch --show-current 2>/dev/null", "r")) {
        char buf[128]{};
        if (fgets(buf, sizeof(buf), p)) {
            info.branch = buf;
            while (!info.branch.empty() && (info.branch.back() == '\n' || info.branch.back() == '\r')) {
                info.branch.pop_back();
            }
        }
        pclose(p);
    }

    if (FILE* p = popen("git status --porcelain 2>/dev/null", "r")) {
        char buf[512]{};
        while (fgets(buf, sizeof(buf), p)) {
            std::string line(buf);
            while (!line.empty() && (line.back() == '\n' || line.back() == '\r')) line.pop_back();
            if (line.size() < 4) continue;
            char x = line[0], y = line[1];
            std::string path = line.substr(3);
            if (!path.empty() && path.front() == '"' && path.back() == '"') {
                path = path.substr(1, path.size() - 2);
            }
            std::string clean = fs::path(path).lexically_normal().string();
            char badge = 'M';
            if (x == '?' && y == '?') badge = 'U';
            else if (x == 'A') badge = 'A';
            info.file_badges[clean] = badge;
        }
        pclose(p);
    }
    return info;
}
