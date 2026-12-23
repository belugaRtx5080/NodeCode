#include "nodecode_core.h"
#include <stdlib.h>
#include <string.h>
#include <float.h>

typedef struct {
    uint32_t node_idx;
    double weight;
} LayoutItem;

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

static double base_node_weight(const FileNode *n) {
    if (!n->is_dir) {
        double rows = (double)(n->total_lines > 0 ? n->total_lines : 1);
        double cols = (double)n->max_line_cols;
        if (cols < 24.0) cols = 24.0;
        if (cols > 160.0) cols = 160.0;
        return rows * cols;
    }
    uint64_t lines = n->code_lines + n->comment_lines + n->blank_lines;
    if (lines > 0) return (double)lines;
    if (n->bytes > 0) return (double)n->bytes * 0.04;
    return 1.0;
}

static void layout_node_children(ProjectIndex *idx, const double *weights, uint32_t parent_idx, float x, float y, float w, float h);

static void squarify_items(ProjectIndex *idx, const double *weights, LayoutItem *items, size_t count, float x, float y, float w, float h) {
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
                cursor_y += item_h;
                if (n->is_dir) {
                    layout_node_children(idx, weights, items[i].node_idx, n->x, n->y, n->w, n->h);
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
                cursor_x += item_w;
                if (n->is_dir) {
                    layout_node_children(idx, weights, items[i].node_idx, n->x, n->y, n->w, n->h);
                }
            }
            cy += strip_thickness;
            ch -= strip_thickness;
        }

        pos = row_end;
    }
}

static void layout_node_children(ProjectIndex *idx, const double *weights, uint32_t parent_idx, float x, float y, float w, float h) {
    if (w <= 4.0f || h <= 4.0f) return;

    float header_h = (parent_idx == 0) ? 0.0f : (h > 22.0f ? 17.0f : 0.0f);
    float pad = 2.0f;
    float inner_x = x + pad;
    float inner_y = y + header_h + pad;
    float inner_w = w - pad * 2.0f;
    float inner_h = h - header_h - pad * 2.0f;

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
            double weight = weights ? weights[k] : base_node_weight(&idx->nodes[k]);
            if (weight <= 0.0) weight = base_node_weight(&idx->nodes[k]);
            items[count].node_idx = (uint32_t)k;
            items[count].weight = weight;
            count++;
        }
    }

    if (count > 0) {
        qsort(items, count, sizeof(LayoutItem), cmp_layout_item_desc);
        squarify_items(idx, weights, items, count, inner_x, inner_y, inner_w, inner_h);
    }

    free(items);
}

void project_compute_layout(ProjectIndex *idx, float width, float height) {
    if (!idx || idx->node_count == 0) return;
    double t0 = now_ms();

    idx->nodes[0].x = 0.0f;
    idx->nodes[0].y = 0.0f;
    idx->nodes[0].w = width;
    idx->nodes[0].h = height;

    double *weights = calloc(idx->node_count, sizeof(double));
    if (weights) {
        for (size_t i = idx->node_count; i-- > 1; ) {
            FileNode *n = &idx->nodes[i];
            double w = n->is_dir ? weights[i] : base_node_weight(n);
            if (w <= 0.0) w = base_node_weight(n);
            weights[i] = w;
            if (n->parent_idx < idx->node_count) {
                weights[n->parent_idx] += w;
            }
        }
    }

    layout_node_children(idx, weights, 0, 0.0f, 0.0f, width, height);
    free(weights);

    idx->telemetry.layout_ms = now_ms() - t0;
    idx->telemetry.total_ms += idx->telemetry.layout_ms;
}
