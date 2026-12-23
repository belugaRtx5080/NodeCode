#ifndef NODECODE_CORE_H
#define NODECODE_CORE_H

#include <stdint.h>
#include <stddef.h>
#include <stdbool.h>
#include <stdatomic.h>

#define MAX_LANGS 32
#define MAX_PATH_LEN 1024

typedef struct {
    char name[32];
    uint64_t files;
    uint64_t code_lines;
    uint64_t comment_lines;
    uint64_t blank_lines;
    uint64_t bytes;
} LangStats;

typedef struct {
    char path[MAX_PATH_LEN];
    char name[256];
    uint32_t parent_idx;
    uint32_t lang_idx;
    uint64_t code_lines;
    uint64_t comment_lines;
    uint64_t blank_lines;
    uint64_t bytes;
    uint32_t max_line_cols;
    uint32_t total_lines;
    bool is_dir;
    float x, y, w, h;
} FileNode;

typedef struct {
    double init_ms;
    double walk_fs_ms;
    double parse_lines_ms;
    double layout_ms;
    double total_ms;
} StartupTelemetry;

typedef struct {
    FileNode *nodes;
    size_t node_count;
    size_t node_capacity;
    LangStats langs[MAX_LANGS];
    size_t lang_count;
    uint64_t total_files;
    uint64_t total_dirs;
    uint64_t total_code_lines;
    uint64_t total_comment_lines;
    uint64_t total_blank_lines;
    uint64_t total_bytes;
    StartupTelemetry telemetry;
    atomic_uint_fast64_t live_files_scanned;
    atomic_uint_fast64_t live_lines_scanned;
    atomic_bool is_scanning;
} ProjectIndex;

double now_ms(void);
void fmt_u64_spaced(uint64_t value, char *buf, size_t buf_size);
void fmt_bytes_mb(uint64_t bytes, char *buf, size_t buf_size);
void fmt_ms(double ms, char *buf, size_t buf_size);

void project_index_init(ProjectIndex *idx);
void project_index_free(ProjectIndex *idx);
bool project_scan_directory(ProjectIndex *idx, const char *root_path);

void project_compute_layout(ProjectIndex *idx, float width, float height);

#endif
