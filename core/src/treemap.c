#include "nodecode_core.h"
#include <stdlib.h>
#include <string.h>
#include <float.h>
#include <math.h>

typedef struct {
    uint32_t node_idx;
    double weight;
} LayoutItem;

typedef struct {
    NodeCodeProgressFn cb;
    void *user;
    uint64_t done;
    uint64_t total;
} LayoutProgress;

static void layout_tick(LayoutProgress *progress) {
    if (!progress) return;
    progress->done++;
    if (progress->cb && (progress->done >= progress->total || (progress->done & 255u) == 0)) {
        progress->cb(progress->user, NODECODE_PROGRESS_LAYOUT, progress->done, progress->total, 0);
    }
}

static int cmp_layout_item_desc(const void *a, const void *b) {
    const LayoutItem *ia = (const LayoutItem *)a;
    const LayoutItem *ib = (const LayoutItem *)b;
    if (ib->weight > ia->weight) return 1;
    if (ib->weight < ia->weight) return -1;
    return 0;
}

static double worst_aspect(const LayoutItem *row, size_t count, double row_sum, double side_len) {
    if (count == 0 || row_sum <= 0.0 || side_len <= 0.0) return DBL_MAX;
    double s2 = side_len * side_len;
    double r2 = row_sum * row_sum;
    double max_val = 0.0;
    for (size_t i = 0; i < count; i++) {
        double w = row[i].weight;
        if (w <= 0.0) continue;
        double a1 = (s2 * w) / r2;
        double a2 = r2 / (s2 * w);
        double aspect = a1 > a2 ? a1 : a2;
        if (aspect > max_val) max_val = aspect;
    }
    return max_val;
}

static double file_weight(const FileNode *n, bool area_all) {
    if (area_all) {
        return n->bytes > 0 ? (double)n->bytes : 1.0;
    }
    if (n->total_lines == 0) return 0.0;
    double rows = (double)n->total_lines;
    double cols = (double)n->max_line_cols;
    if (cols < 20.0) cols = 20.0;
    if (cols > 120.0) cols = 120.0;
    return rows * cols;
}

static double base_node_weight(const FileNode *n, bool area_all) {
    if (!n->is_dir) return file_weight(n, area_all);
    uint64_t lines = n->code_lines + n->comment_lines + n->blank_lines;
    return (double)lines;
}

static void layout_node_children(ProjectIndex *idx, const double *weights, uint32_t parent_idx,
                                 float x, float y, float w, float h, bool area_all,
                                 LayoutProgress *progress);

static void squarify_items(ProjectIndex *idx, const double *weights, LayoutItem *items, size_t count,
                           float x, float y, float w, float h, bool area_all,
                           LayoutProgress *progress) {
    if (count == 0 || w <= 0.5f || h <= 0.5f) return;

    double total_weight = 0.0;
    for (size_t i = 0; i < count; i++) {
        total_weight += items[i].weight;
    }
    if (total_weight <= 0.0) return;

    double total_area = (double)w * (double)h;
    double scale = total_area / total_weight;
    for (size_t i = 0; i < count; i++) {
        items[i].weight *= scale;
    }

    size_t pos = 0;
    float cx = x;
    float cy = y;
    float cw = w;
    float ch = h;

    while (pos < count && cw > 0.5f && ch > 0.5f) {
        bool vertical_strip = (cw >= ch);
        double side = vertical_strip ? (double)ch : (double)cw;

        size_t row_end = pos + 1;
        double row_sum = items[pos].weight;
        double best_aspect = worst_aspect(&items[pos], 1, row_sum, side);

        while (row_end < count) {
            double next_sum = row_sum + items[row_end].weight;
            double next_aspect = worst_aspect(&items[pos], row_end - pos + 1, next_sum, side);
            if (next_aspect <= best_aspect) {
                best_aspect = next_aspect;
                row_sum = next_sum;
                row_end++;
            } else {
                break;
            }
        }

        float strip_thickness = (float)(row_sum / side);
        if (vertical_strip) {
            if (strip_thickness > cw) strip_thickness = cw;
            float cursor_y = cy;
            for (size_t i = pos; i < row_end; i++) {
                float item_h = (i + 1 == row_end) ? (cy + ch - cursor_y) : (float)(items[i].weight / strip_thickness);
                if (item_h < 0.0f) item_h = 0.0f;
                FileNode *n = &idx->nodes[items[i].node_idx];
                n->x = cx;
                n->y = cursor_y;
                n->w = strip_thickness;
                n->h = item_h;
                layout_tick(progress);
                cursor_y += item_h;
                if (n->is_dir) {
                    layout_node_children(idx, weights, items[i].node_idx, n->x, n->y, n->w, n->h, area_all, progress);
                }
            }
            cx += strip_thickness;
            cw -= strip_thickness;
        } else {
            if (strip_thickness > ch) strip_thickness = ch;
            float cursor_x = cx;
            for (size_t i = pos; i < row_end; i++) {
                float item_w = (i + 1 == row_end) ? (cx + cw - cursor_x) : (float)(items[i].weight / strip_thickness);
                if (item_w < 0.0f) item_w = 0.0f;
                FileNode *n = &idx->nodes[items[i].node_idx];
                n->x = cursor_x;
                n->y = cy;
                n->w = item_w;
                n->h = strip_thickness;
                layout_tick(progress);
                cursor_x += item_w;
                if (n->is_dir) {
                    layout_node_children(idx, weights, items[i].node_idx, n->x, n->y, n->w, n->h, area_all, progress);
                }
            }
            cy += strip_thickness;
            ch -= strip_thickness;
        }

        pos = row_end;
    }
}

static void layout_node_children(ProjectIndex *idx, const double *weights, uint32_t parent_idx,
                                 float x, float y, float w, float h, bool area_all,
                                 LayoutProgress *progress) {
    if (w <= 4.0f || h <= 4.0f) return;

    float header_h = (parent_idx == 0) ? 0.0f : (h > 18.0f ? 14.0f : 0.0f);
    float inner_x = x;
    float inner_y = y + header_h;
    float inner_w = w;
    float inner_h = h - header_h;

    if (inner_w <= 2.0f || inner_h <= 2.0f) return;

    size_t cap = 64;
    size_t count = 0;
    LayoutItem *items = malloc(cap * sizeof(LayoutItem));
    if (!items) return;

    for (size_t k = parent_idx + 1; k < idx->node_count; k++) {
        if (idx->nodes[k].parent_idx == parent_idx) {
            if (count >= cap) {
                cap *= 2;
                LayoutItem *grown = realloc(items, cap * sizeof(LayoutItem));
                if (!grown) break;
                items = grown;
            }
            double weight = weights ? weights[k] : base_node_weight(&idx->nodes[k], area_all);
            if (weight <= 0.0) continue;
            items[count].node_idx = (uint32_t)k;
            items[count].weight = weight;
            count++;
        }
    }

    if (count > 0) {
        qsort(items, count, sizeof(LayoutItem), cmp_layout_item_desc);
        squarify_items(idx, weights, items, count, inner_x, inner_y, inner_w, inner_h, area_all, progress);
    }

    free(items);
}

static int grid_digits(uint32_t value) {
    uint32_t n = value < 1 ? 1 : value;
    int digits = 1;
    while (n >= 10) { n /= 10; digits++; }
    return digits;
}

static void bake_grid_plan(FileNode *n) {
    if (n->is_dir) return;
    uint32_t total = n->total_lines < 1 ? 1 : n->total_lines;
    if (total > 1024) total = 1024;
    uint32_t max_cols = n->max_line_cols > 16 ? n->max_line_cols : 16;
    float content_w = n->w - 4.0f, content_h = n->h - 4.0f;
    if (content_w < 1.0f) content_w = n->w > 1.0f ? n->w : 1.0f;
    if (content_h < 1.0f) content_h = n->h > 1.0f ? n->h : 1.0f;
    float text_cols = (float)(max_cols < 20 ? 20 : (max_cols > 120 ? 120 : max_cols));
    float chars = text_cols + (float)(grid_digits(total) + 1);
    float ideal = sqrtf(((content_w / content_h) * (float)total) / (chars * 0.48f));
    uint32_t max_by_rows = (uint32_t)ceilf((float)total / 4.0f);
    if (max_by_rows < 1) max_by_rows = 1;
    uint32_t cols = (uint32_t)llroundf(ideal);
    if (cols < 1) cols = 1;
    if (cols > 64) cols = 64;
    if (cols > max_by_rows) cols = max_by_rows;
    if (cols > total) cols = total;
    uint32_t rows_per_col = (total + cols - 1) / cols;
    uint32_t used_cols = (total + rows_per_col - 1) / rows_per_col;
    if (used_cols < 1) used_cols = 1;
    n->grid_cols = used_cols;
    n->grid_rows_per_col = rows_per_col;
    n->grid_line_h = content_h / (float)rows_per_col;
    n->grid_col_w = content_w / (float)used_cols;
}

static void compute_layout_internal(ProjectIndex *idx, float width, float height, bool area_all,
                                    NodeCodeProgressFn progress, void *user) {
    if (!idx || idx->node_count == 0) return;
    double t0 = now_ms();

    LayoutProgress lp;
    lp.cb = progress;
    lp.user = user;
    lp.done = 0;
    lp.total = (uint64_t)idx->node_count;
    if (progress) {
        progress(user, NODECODE_PROGRESS_LAYOUT, 0, lp.total, 0);
    }

    idx->nodes[0].x = 0.0f;
    idx->nodes[0].y = 0.0f;
    idx->nodes[0].w = width;
    idx->nodes[0].h = height;
    layout_tick(&lp);

    double *weights = calloc(idx->node_count, sizeof(double));
    if (weights) {
        for (size_t i = idx->node_count; i-- > 1; ) {
            FileNode *n = &idx->nodes[i];
            double w = n->is_dir ? weights[i] : file_weight(n, area_all);
            if (w < 0.0) w = 0.0;
            weights[i] = w;
            if (n->parent_idx < idx->node_count) {
                weights[n->parent_idx] += w;
            }
        }
    }

    layout_node_children(idx, weights, 0, 0.0f, 0.0f, width, height, area_all, &lp);
    free(weights);

    for (size_t i = 1; i < idx->node_count; i++) {
        bake_grid_plan(&idx->nodes[i]);
    }

    project_build_quadtree(idx, width, height);

    if (progress) {
        progress(user, NODECODE_PROGRESS_LAYOUT, lp.total, lp.total, 0);
    }
    idx->telemetry.layout_ms = now_ms() - t0;
    idx->telemetry.total_ms += idx->telemetry.layout_ms;
}

void project_compute_layout(ProjectIndex *idx, float width, float height) {
    compute_layout_internal(idx, width, height, false, NULL, NULL);
}

void project_compute_layout_area(ProjectIndex *idx, float width, float height, bool area_all) {
    compute_layout_internal(idx, width, height, area_all, NULL, NULL);
}

void project_compute_layout_ex(ProjectIndex *idx, float width, float height, bool area_all,
                               NodeCodeProgressFn progress, void *user) {
    compute_layout_internal(idx, width, height, area_all, progress, user);
}
