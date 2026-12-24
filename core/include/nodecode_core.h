#ifndef NODECODE_CORE_H
#define NODECODE_CORE_H

#include <stdint.h>
#include <stddef.h>
#include <stdbool.h>
#include <stdatomic.h>

#define MAX_LANGS 32
#define MAX_PATH_LEN 1024
#define NODECODE_PROGRESS_WALK 1
#define NODECODE_PROGRESS_PARSE 2
#define NODECODE_PROGRESS_LAYOUT 3
#define NODECODE_WORLD_WIDTH 4096.0f
#define NODECODE_WORLD_HEIGHT 2560.0f

typedef void (*NodeCodeProgressFn)(void *user, uint32_t stage, uint64_t done, uint64_t total, uint64_t lines);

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
    uint32_t grid_cols;
    uint32_t grid_rows_per_col;
    float grid_line_h;
    float grid_col_w;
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
    uint64_t skipped_binary;
    uint64_t skipped_oversized;
    uint64_t symlink_count;
    StartupTelemetry telemetry;
    atomic_uint_fast64_t live_files_scanned;
    atomic_uint_fast64_t live_lines_scanned;
    atomic_bool is_scanning;
} ProjectIndex;

double now_ms(void);
void fmt_u64_spaced(uint64_t value, char *buf, size_t buf_size);
void fmt_bytes_mb(uint64_t bytes, char *buf, size_t buf_size);
void fmt_ms(double ms, char *buf, size_t buf_size);

bool nodecode_count_file_lines(FileNode *node);

void project_index_init(ProjectIndex *idx);
void project_index_free(ProjectIndex *idx);
bool project_scan_directory(ProjectIndex *idx, const char *root_path);
bool project_scan_directory_progress(ProjectIndex *idx, const char *root_path, NodeCodeProgressFn progress, void *user);

void project_compute_layout(ProjectIndex *idx, float width, float height);
void project_compute_layout_area(ProjectIndex *idx, float width, float height, bool area_all);
void project_compute_layout_ex(ProjectIndex *idx, float width, float height, bool area_all, NodeCodeProgressFn progress, void *user);

#endif
