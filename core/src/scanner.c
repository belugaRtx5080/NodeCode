#define _DEFAULT_SOURCE
#include "nodecode_core.h"
#include <stdlib.h>
#include <string.h>
#include <stdio.h>
#include <dirent.h>
#include <sys/stat.h>
#include <unistd.h>
#include <pthread.h>

#define MAX_SCAN_FILE_BYTES (8ULL * 1024ULL * 1024ULL)
#define INITIAL_NODE_CAPACITY 8192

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
        size_t new_cap = idx->node_capacity == 0 ? INITIAL_NODE_CAPACITY : idx->node_capacity * 2;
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

typedef struct {
    ProjectIndex *idx;
    const uint32_t *files;
    size_t file_count;
    atomic_size_t next;
    atomic_uint_fast64_t processed;
    NodeCodeProgressFn progress;
    void *user;
} ParseJob;

typedef struct {
    ParseJob *job;
    pthread_t thread;
    bool started;
    uint64_t skipped_binary;
    uint64_t skipped_oversized;
} ParseWorker;

static void parse_worker_run(ParseWorker *worker) {
    ParseJob *job = worker->job;
    ProjectIndex *idx = job->idx;
    for (;;) {
        size_t pos = atomic_fetch_add_explicit(&job->next, 1, memory_order_relaxed);
        if (pos >= job->file_count) break;
        FileNode *n = &idx->nodes[job->files[pos]];
        if (n->bytes > MAX_SCAN_FILE_BYTES) {
            worker->skipped_oversized++;
        } else if (!nodecode_count_file_lines(n)) {
            worker->skipped_binary++;
        }
        uint64_t lines_added = n->code_lines + n->comment_lines + n->blank_lines;
        atomic_fetch_add_explicit(&idx->live_lines_scanned, lines_added, memory_order_relaxed);
        uint64_t done = atomic_fetch_add_explicit(&job->processed, 1, memory_order_relaxed) + 1;
        if (job->progress && (done >= idx->total_files || (done & 31u) == 0)) {
            uint64_t live = atomic_load_explicit(&idx->live_lines_scanned, memory_order_relaxed);
            job->progress(job->user, NODECODE_PROGRESS_PARSE, done, idx->total_files, live);
        }
    }
}

static void *parse_worker_entry(void *arg) {
    parse_worker_run((ParseWorker *)arg);
    return NULL;
}

static void run_parse_pool(ProjectIndex *idx, const uint32_t *files, size_t file_count,
                           NodeCodeProgressFn progress, void *user,
                           uint64_t *skipped_binary, uint64_t *skipped_oversized) {
    *skipped_binary = 0;
    *skipped_oversized = 0;
    if (file_count == 0) return;

    long online = sysconf(_SC_NPROCESSORS_ONLN);
    size_t nthreads = online > 0 ? (size_t)online : 1;
    if (nthreads > file_count) nthreads = file_count;
    if (nthreads > 64) nthreads = 64;
    if (nthreads < 1) nthreads = 1;

    ParseJob job;
    memset(&job, 0, sizeof(job));
    job.idx = idx;
    job.files = files;
    job.file_count = file_count;
    atomic_init(&job.next, 0);
    atomic_init(&job.processed, 0);
    job.progress = progress;
    job.user = user;

    ParseWorker workers[64];
    memset(workers, 0, sizeof(workers));
    for (size_t i = 0; i < nthreads; i++) {
        workers[i].job = &job;
        int rc = pthread_create(&workers[i].thread, NULL, parse_worker_entry, &workers[i]);
        workers[i].started = (rc == 0);
        if (!workers[i].started) parse_worker_run(&workers[i]);
    }
    for (size_t i = 0; i < nthreads; i++) {
        if (workers[i].started) pthread_join(workers[i].thread, NULL);
        *skipped_binary += workers[i].skipped_binary;
        *skipped_oversized += workers[i].skipped_oversized;
    }
}

void project_index_init(ProjectIndex *idx) {
    memset(idx, 0, sizeof(ProjectIndex));
    atomic_init(&idx->live_files_scanned, 0);
    atomic_init(&idx->live_lines_scanned, 0);
    atomic_init(&idx->is_scanning, false);
}

void project_index_free(ProjectIndex *idx) {
    if (!idx) return;
    free(idx->nodes);
    idx->nodes = NULL;
    idx->node_count = 0;
    idx->node_capacity = 0;
    project_quadtree_free(idx);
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
    idx->telemetry.walk_fs_ms = now_ms() - t_walk_start;

    double t_parse_start = now_ms();
    if (progress) progress(user, NODECODE_PROGRESS_PARSE, 0, idx->total_files, 0);
    uint32_t *file_indices = NULL;
    if (idx->total_files > 0) {
        file_indices = malloc((size_t)idx->total_files * sizeof(uint32_t));
    }
    size_t file_pos = 0;
    if (file_indices) {
        for (size_t i = 1; i < idx->node_count; i++) {
            if (!idx->nodes[i].is_dir) {
                file_indices[file_pos++] = (uint32_t)i;
            }
        }
    }
    uint64_t skipped_binary = 0;
    uint64_t skipped_oversized = 0;
    if (file_indices) {
        run_parse_pool(idx, file_indices, file_pos, progress, user,
                       &skipped_binary, &skipped_oversized);
        free(file_indices);
    }
    idx->skipped_binary += skipped_binary;
    idx->skipped_oversized += skipped_oversized;

    for (size_t i = 1; i < idx->node_count; i++) {
        FileNode *n = &idx->nodes[i];
        if (n->is_dir) continue;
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
    }
    if (progress && idx->total_files > 0) {
        uint64_t live = atomic_load_explicit(&idx->live_lines_scanned, memory_order_relaxed);
        progress(user, NODECODE_PROGRESS_PARSE, idx->total_files, idx->total_files, live);
    }
    idx->telemetry.parse_lines_ms = now_ms() - t_parse_start;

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
