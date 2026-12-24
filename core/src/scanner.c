#define _DEFAULT_SOURCE
#include "nodecode_core.h"
#include <stdlib.h>
#include <string.h>
#include <stdio.h>
#include <dirent.h>
#include <sys/stat.h>
#include <sys/mman.h>
#include <fcntl.h>
#include <unistd.h>
#include <ctype.h>

#define MAX_SCAN_FILE_BYTES (8ULL * 1024ULL * 1024ULL)

static uint32_t get_or_add_lang(ProjectIndex *idx, const char *filename) {
    const char *ext = strrchr(filename, '.');
    const char *lang_name = "Other";

    if (ext && ext[1] != '\0') {
        ext++;
        if (strcmp(ext, "c") == 0 || strcmp(ext, "h") == 0) lang_name = "C";
        else if (strcmp(ext, "cpp") == 0 || strcmp(ext, "hpp") == 0 || strcmp(ext, "cc") == 0) lang_name = "C++";
        else if (strcmp(ext, "rs") == 0) lang_name = "Rust";
        else if (strcmp(ext, "py") == 0) lang_name = "Python";
        else if (strcmp(ext, "js") == 0 || strcmp(ext, "jsx") == 0) lang_name = "JavaScript";
        else if (strcmp(ext, "ts") == 0 || strcmp(ext, "tsx") == 0) lang_name = "TypeScript";
        else if (strcmp(ext, "glsl") == 0 || strcmp(ext, "wgsl") == 0 || strcmp(ext, "hlsl") == 0) lang_name = "Shader";
        else if (strcmp(ext, "sh") == 0 || strcmp(ext, "fish") == 0) lang_name = "Shell";
        else if (strcmp(ext, "json") == 0 || strcmp(ext, "toml") == 0 || strcmp(ext, "yaml") == 0) lang_name = "Config";
        else if (strcmp(ext, "md") == 0 || strcmp(ext, "txt") == 0) lang_name = "Text";
    }

    for (size_t i = 0; i < idx->lang_count; i++)
        if (strcmp(idx->langs[i].name, lang_name) == 0) return (uint32_t)i;
    if (idx->lang_count < MAX_LANGS) {
        uint32_t new_idx = (uint32_t)idx->lang_count++;
        memset(&idx->langs[new_idx], 0, sizeof(LangStats));
        snprintf(idx->langs[new_idx].name, sizeof(idx->langs[new_idx].name), "%s", lang_name);
        return new_idx;
    }
    return 0;
}

static bool should_ignore_dir(const char *name) {
    return strcmp(name, ".") == 0 || strcmp(name, "..") == 0 || strcmp(name, ".git") == 0 ||
           strcmp(name, "target") == 0 || strcmp(name, "node_modules") == 0 ||
           strcmp(name, "__pycache__") == 0 || strcmp(name, "build") == 0;
}

static uint32_t push_node(ProjectIndex *idx, const FileNode *node) {
    if (idx->node_count >= idx->node_capacity) {
        size_t new_cap = idx->node_capacity == 0 ? 4096 : idx->node_capacity * 2;
        FileNode *grown = realloc(idx->nodes, new_cap * sizeof(FileNode));
        if (!grown) return UINT32_MAX;
        idx->nodes = grown;
        idx->node_capacity = new_cap;
    }
    uint32_t pos = (uint32_t)idx->node_count++;
    idx->nodes[pos] = *node;
    return pos;
}

static void walk_dir_recursive(ProjectIndex *idx, const char *dir_path, uint32_t parent_idx,
                               NodeCodeProgressFn progress, void *user) {
    DIR *d = opendir(dir_path);
    if (!d) return;
    struct dirent *entry;
    while ((entry = readdir(d)) != NULL) {
        if (should_ignore_dir(entry->d_name)) continue;
        char full_path[MAX_PATH_LEN];
        int written = snprintf(full_path, sizeof(full_path), "%s/%s", dir_path, entry->d_name);
        if (written < 0 || (size_t)written >= sizeof(full_path)) continue;
        struct stat st;
        if (lstat(full_path, &st) != 0) continue;
        if (S_ISLNK(st.st_mode)) {
            idx->symlink_count++;
            continue;
        }
        if (S_ISDIR(st.st_mode)) {
            FileNode dir_node;
            memset(&dir_node, 0, sizeof(dir_node));
            snprintf(dir_node.path, sizeof(dir_node.path), "%s", full_path);
            snprintf(dir_node.name, sizeof(dir_node.name), "%s", entry->d_name);
            dir_node.parent_idx = parent_idx;
            dir_node.is_dir = true;
            uint32_t this_idx = push_node(idx, &dir_node);
            if (this_idx != UINT32_MAX) {
                idx->total_dirs++;
                walk_dir_recursive(idx, full_path, this_idx, progress, user);
            }
        } else if (S_ISREG(st.st_mode)) {
            FileNode file_node;
            memset(&file_node, 0, sizeof(file_node));
            snprintf(file_node.path, sizeof(file_node.path), "%s", full_path);
            snprintf(file_node.name, sizeof(file_node.name), "%s", entry->d_name);
            file_node.parent_idx = parent_idx;
            file_node.is_dir = false;
            file_node.bytes = (uint64_t)st.st_size;
            file_node.lang_idx = get_or_add_lang(idx, entry->d_name);
            if (push_node(idx, &file_node) != UINT32_MAX) {
                idx->total_files++;
                atomic_fetch_add_explicit(&idx->live_files_scanned, 1, memory_order_relaxed);
                if (progress) progress(user, NODECODE_PROGRESS_WALK, idx->total_files, 0, 0);
            }
        }
    }
    closedir(d);
}

static bool count_file_lines(FileNode *node) {
    if (node->bytes == 0) return true;

    int fd = open(node->path, O_RDONLY);
    if (fd < 0) return true;

    char *data = mmap(NULL, node->bytes, PROT_READ, MAP_PRIVATE, fd, 0);
    close(fd);
    if (data == MAP_FAILED) return true;

    size_t check_len = node->bytes < 512 ? node->bytes : 512;
    for (size_t i = 0; i < check_len; i++) {
        if (data[i] == '\0') {
            munmap(data, node->bytes);
            return false;
        }
    }

    bool in_block_comment = false;
    size_t pos = 0;
    while (pos < node->bytes) {
        size_t line_start = pos;
        while (pos < node->bytes && data[pos] != '\n') {
            pos++;
        }
        size_t line_end = pos;
        if (pos < node->bytes && data[pos] == '\n') {
            pos++;
        }

        node->total_lines++;
        uint32_t cols = 0;
        for (size_t k = line_start; k < line_end; k++) {
            unsigned char c = (unsigned char)data[k];
            if (c == '\r') continue;
            if ((c & 0xC0) != 0x80 && cols < 240) {
                cols++;
            }
        }
        if (cols > node->max_line_cols) {
            node->max_line_cols = cols;
        }

        size_t p = line_start;
        while (p < line_end && (data[p] == ' ' || data[p] == '\t' || data[p] == '\r')) {
            p++;
        }
        if (p == line_end) {
            node->blank_lines++;
            continue;
        }
        if (in_block_comment) {
            node->comment_lines++;
            for (size_t k = p; k + 1 < line_end; k++) {
                if (data[k] == '*' && data[k + 1] == '/') {
                    in_block_comment = false;
                    break;
                }
            }
            continue;
        }
        if (p + 1 < line_end && data[p] == '/' && data[p + 1] == '/') {
            node->comment_lines++;
            continue;
        }
        if (data[p] == '#') {
            node->comment_lines++;
            continue;
        }
        if (p + 1 < line_end && data[p] == '/' && data[p + 1] == '*') {
            node->comment_lines++;
            in_block_comment = true;
            for (size_t k = p + 2; k + 1 < line_end; k++) {
                if (data[k] == '*' && data[k + 1] == '/') {
                    in_block_comment = false;
                    break;
                }
            }
            continue;
        }
        node->code_lines++;
    }
    munmap(data, node->bytes);
    return true;
}

void project_index_init(ProjectIndex *idx) {
    memset(idx, 0, sizeof(ProjectIndex));
    atomic_init(&idx->live_files_scanned, 0);
    atomic_init(&idx->live_lines_scanned, 0);
    atomic_init(&idx->is_scanning, false);
}

void project_index_free(ProjectIndex *idx) {
    free(idx->nodes);
    idx->nodes = NULL;
    idx->node_count = 0;
    idx->node_capacity = 0;
}

static bool scan_directory_impl(ProjectIndex *idx, const char *root_path,
                                NodeCodeProgressFn progress, void *user) {
    project_index_free(idx);
    project_index_init(idx);

    double t0 = now_ms();
    atomic_store(&idx->is_scanning, true);
    FileNode root;
    memset(&root, 0, sizeof(root));
    snprintf(root.path, sizeof(root.path), "%s", root_path);
    snprintf(root.name, sizeof(root.name), "%s", root_path);
    root.parent_idx = UINT32_MAX;
    root.is_dir = true;
    push_node(idx, &root);

    double t_walk_start = now_ms();
    walk_dir_recursive(idx, root_path, 0, progress, user);
    double t_walk_end = now_ms();
    idx->telemetry.walk_fs_ms = t_walk_end - t_walk_start;

    double t_parse_start = now_ms();
    if (progress) {
        progress(user, NODECODE_PROGRESS_PARSE, 0, idx->total_files, 0);
    }
    uint64_t processed_files = 0;
    for (size_t i = 1; i < idx->node_count; i++) {
        FileNode *n = &idx->nodes[i];
        if (n->is_dir) continue;
        if (n->bytes > MAX_SCAN_FILE_BYTES) {
            idx->skipped_oversized++;
        } else if (!count_file_lines(n)) {
            idx->skipped_binary++;
        }
        LangStats *ls = &idx->langs[n->lang_idx];
        ls->files++;
        ls->code_lines += n->code_lines;
        ls->comment_lines += n->comment_lines;
        ls->blank_lines += n->blank_lines;
        ls->bytes += n->bytes;
        idx->total_code_lines += n->code_lines;
        idx->total_comment_lines += n->comment_lines;
        idx->total_blank_lines += n->blank_lines;
        idx->total_bytes += n->bytes;
        uint64_t lines_added = n->code_lines + n->comment_lines + n->blank_lines;
        atomic_fetch_add_explicit(&idx->live_lines_scanned, lines_added, memory_order_relaxed);
        processed_files++;
        if (progress) {
            uint64_t live = atomic_load_explicit(&idx->live_lines_scanned, memory_order_relaxed);
            progress(user, NODECODE_PROGRESS_PARSE, processed_files, idx->total_files, live);
        }
    }
    double t_parse_end = now_ms();
    idx->telemetry.parse_lines_ms = t_parse_end - t_parse_start;

    for (size_t i = idx->node_count; i > 1; i--) {
        FileNode *n = &idx->nodes[i - 1];
        if (n->parent_idx != UINT32_MAX) {
            FileNode *parent = &idx->nodes[n->parent_idx];
            parent->bytes += n->bytes;
            parent->code_lines += n->code_lines;
            parent->comment_lines += n->comment_lines;
            parent->blank_lines += n->blank_lines;
        }
    }
    idx->telemetry.total_ms = now_ms() - t0;
    atomic_store(&idx->is_scanning, false);
    return true;
}

bool project_scan_directory(ProjectIndex *idx, const char *root_path) {
    return scan_directory_impl(idx, root_path, NULL, NULL);
}
bool project_scan_directory_progress(ProjectIndex *idx, const char *root_path,
                                     NodeCodeProgressFn progress, void *user) {
    return scan_directory_impl(idx, root_path, progress, user);
}
