#include "nodecode_core.h"
#include <stdlib.h>
#include <string.h>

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

static void slice_and_dice(ProjectIndex *idx, LayoutItem *items, size_t count, float x, float y, float w, float h, int depth) {
    if (count == 0 || w <= 0.0f || h <= 0.0f) return;

    double total_weight = 0.0;
    for (size_t i = 0; i < count; i++) {
        total_weight += items[i].weight;
    }
    if (total_weight <= 0.0) return;

    bool horizontal = (w >= h);
    float cursor = horizontal ? x : y;

    for (size_t i = 0; i < count; i++) {
        double ratio = items[i].weight / total_weight;
        FileNode *n = &idx->nodes[items[i].node_idx];

        if (horizontal) {
            float item_w = (float)(w * ratio);
            n->x = cursor;
            n->y = y;
            n->w = item_w;
            n->h = h;
            cursor += item_w;
        } else {
            float item_h = (float)(h * ratio);
            n->x = x;
            n->y = cursor;
            n->w = w;
            n->h = item_h;
            cursor += item_h;
        }

        if (n->is_dir && n->w > 4.0f && n->h > 4.0f) {
            float header_h = n->h > 22.0f ? 18.0f : 0.0f;
            float pad = 2.0f;
            float inner_x = n->x + pad;
            float inner_y = n->y + header_h + pad;
            float inner_w = n->w - pad * 2.0f;
            float inner_h = n->h - header_h - pad * 2.0f;

            if (inner_w > 2.0f && inner_h > 2.0f) {
                size_t child_cap = 64;
                size_t child_count = 0;
                LayoutItem *children = malloc(child_cap * sizeof(LayoutItem));
                if (children) {
                    for (size_t k = items[i].node_idx + 1; k < idx->node_count; k++) {
                        if (idx->nodes[k].parent_idx == items[i].node_idx) {
                            if (child_count >= child_cap) {
                                child_cap *= 2;
                                LayoutItem *grown = realloc(children, child_cap * sizeof(LayoutItem));
                                if (!grown) break;
                                children = grown;
                            }
                            uint64_t lines = idx->nodes[k].code_lines + idx->nodes[k].comment_lines + idx->nodes[k].blank_lines;
                            double weight = lines > 0 ? (double)lines : (idx->nodes[k].bytes > 0 ? (double)idx->nodes[k].bytes * 0.05 : 1.0);
                            children[child_count].node_idx = (uint32_t)k;
                            children[child_count].weight = weight;
                            child_count++;
                        }
                    }
                    if (child_count > 0) {
                        qsort(children, child_count, sizeof(LayoutItem), cmp_layout_item_desc);
                        slice_and_dice(idx, children, child_count, inner_x, inner_y, inner_w, inner_h, depth + 1);
                    }
                    free(children);
                }
            }
        }
    }
}

void project_compute_layout(ProjectIndex *idx, float width, float height) {
    if (!idx || idx->node_count == 0) return;
    double t0 = now_ms();

    idx->nodes[0].x = 0.0f;
    idx->nodes[0].y = 0.0f;
    idx->nodes[0].w = width;
    idx->nodes[0].h = height;

    size_t root_cap = 64;
    size_t root_count = 0;
    LayoutItem *root_items = malloc(root_cap * sizeof(LayoutItem));
    if (!root_items) return;

    for (size_t i = 1; i < idx->node_count; i++) {
        if (idx->nodes[i].parent_idx == 0) {
            if (root_count >= root_cap) {
                root_cap *= 2;
                LayoutItem *grown = realloc(root_items, root_cap * sizeof(LayoutItem));
                if (!grown) break;
                root_items = grown;
            }
            uint64_t lines = idx->nodes[i].code_lines + idx->nodes[i].comment_lines + idx->nodes[i].blank_lines;
            double weight = lines > 0 ? (double)lines : (idx->nodes[i].bytes > 0 ? (double)idx->nodes[i].bytes * 0.05 : 1.0);
            root_items[root_count].node_idx = (uint32_t)i;
            root_items[root_count].weight = weight;
            root_count++;
        }
    }

    if (root_count > 0) {
        qsort(root_items, root_count, sizeof(LayoutItem), cmp_layout_item_desc);
        slice_and_dice(idx, root_items, root_count, 2.0f, 2.0f, width - 4.0f, height - 4.0f, 0);
    }

    free(root_items);
    idx->telemetry.layout_ms = now_ms() - t0;
    idx->telemetry.total_ms += idx->telemetry.layout_ms;
}
