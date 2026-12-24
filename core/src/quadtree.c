#include "nodecode_core.h"
#include <stdlib.h>
#include <string.h>

#define QUAD_MAX_DEPTH 8

static uint32_t push_quad(ProjectIndex *idx, float x0, float y0, float x1, float y1) {
    if (idx->quad_node_count >= idx->quad_node_capacity) {
        size_t cap = idx->quad_node_capacity == 0 ? 1024 : idx->quad_node_capacity * 2;
        QuadNode *grown = realloc(idx->quad_nodes, cap * sizeof(QuadNode));
        if (!grown) return UINT32_MAX;
        idx->quad_nodes = grown;
        idx->quad_node_capacity = cap;
    }
    uint32_t pos = (uint32_t)idx->quad_node_count++;
    QuadNode *q = &idx->quad_nodes[pos];
    q->x0 = x0;
    q->y0 = y0;
    q->x1 = x1;
    q->y1 = y1;
    q->head = UINT32_MAX;
    for (int i = 0; i < 4; i++) q->child[i] = UINT32_MAX;
    return pos;
}

static bool push_entry(ProjectIndex *idx, uint32_t quad, uint32_t node_idx) {
    if (idx->quad_entry_count >= idx->quad_entry_capacity) {
        size_t cap = idx->quad_entry_capacity == 0 ? 4096 : idx->quad_entry_capacity * 2;
        QuadEntry *grown = realloc(idx->quad_entries, cap * sizeof(QuadEntry));
        if (!grown) return false;
        idx->quad_entries = grown;
        idx->quad_entry_capacity = cap;
    }
    uint32_t pos = (uint32_t)idx->quad_entry_count++;
    QuadEntry *entry = &idx->quad_entries[pos];
    entry->node_idx = node_idx;
    entry->next = idx->quad_nodes[quad].head;
    idx->quad_nodes[quad].head = pos;
    return true;
}

static void insert_node(ProjectIndex *idx, uint32_t node_idx, float world_w, float world_h) {
    const FileNode *n = &idx->nodes[node_idx];
    if (n->w <= 0.0f || n->h <= 0.0f) return;
    uint32_t quad = 0;
    for (int depth = 0; depth < QUAD_MAX_DEPTH; depth++) {
        QuadNode *q = &idx->quad_nodes[quad];
        float mx = (q->x0 + q->x1) * 0.5f;
        float my = (q->y0 + q->y1) * 0.5f;
        if (q->x1 - q->x0 < 0.0625f || q->y1 - q->y0 < 0.0625f) break;
        bool left = n->x + n->w <= mx;
        bool right = n->x >= mx;
        bool top = n->y + n->h <= my;
        bool bottom = n->y >= my;
        if ((!left && !right) || (!top && !bottom)) break;
        int cx = right ? 1 : 0;
        int cy = bottom ? 1 : 0;
        int slot = cy * 2 + cx;
        float nx0 = cx ? mx : q->x0;
        float nx1 = cx ? q->x1 : mx;
        float ny0 = cy ? my : q->y0;
        float ny1 = cy ? q->y1 : my;
        if (q->child[slot] == UINT32_MAX) {
            uint32_t created = push_quad(idx, nx0, ny0, nx1, ny1);
            if (created == UINT32_MAX) break;
            idx->quad_nodes[quad].child[slot] = created;
        }
        quad = idx->quad_nodes[quad].child[slot];
        (void)world_w;
        (void)world_h;
    }
    push_entry(idx, quad, node_idx);
}

void project_quadtree_free(ProjectIndex *idx) {
    if (!idx) return;
    free(idx->quad_nodes);
    free(idx->quad_entries);
    idx->quad_nodes = NULL;
    idx->quad_entries = NULL;
    idx->quad_node_count = 0;
    idx->quad_node_capacity = 0;
    idx->quad_entry_count = 0;
    idx->quad_entry_capacity = 0;
}

void project_build_quadtree(ProjectIndex *idx, float width, float height) {
    project_quadtree_free(idx);
    if (!idx || idx->node_count == 0 || width <= 0.0f || height <= 0.0f) return;
    if (push_quad(idx, 0.0f, 0.0f, width, height) == UINT32_MAX) return;
    size_t entry_hint = idx->node_count > 1 ? idx->node_count - 1 : 0;
    if (entry_hint > 0) {
        idx->quad_entries = malloc(entry_hint * sizeof(QuadEntry));
        if (idx->quad_entries) {
            idx->quad_entry_capacity = entry_hint;
        }
    }
    for (size_t i = 1; i < idx->node_count; i++) {
        insert_node(idx, (uint32_t)i, width, height);
    }
}

static void query_quad(const ProjectIndex *idx, uint32_t quad,
                       float vx0, float vy0, float vx1, float vy1,
                       float sx, float sy, uint32_t *out, size_t max_out, size_t *count) {
    if (*count >= max_out || quad >= idx->quad_node_count) return;
    const QuadNode *q = &idx->quad_nodes[quad];
    if (q->x1 < vx0 || q->x0 > vx1 || q->y1 < vy0 || q->y0 > vy1) return;
    if ((q->x1 - q->x0) * sx < 2.0f || (q->y1 - q->y0) * sy < 2.0f) return;
    uint32_t e = q->head;
    while (e != UINT32_MAX && *count < max_out) {
        const QuadEntry *entry = &idx->quad_entries[e];
        const FileNode *n = &idx->nodes[entry->node_idx];
        float nx1 = n->x + n->w;
        float ny1 = n->y + n->h;
        if (nx1 >= vx0 && n->x <= vx1 && ny1 >= vy0 && n->y <= vy1 &&
            n->w * sx >= 2.0f && n->h * sy >= 2.0f) {
            out[(*count)++] = entry->node_idx;
        }
        e = entry->next;
    }
    for (int i = 0; i < 4 && *count < max_out; i++) {
        uint32_t child = q->child[i];
        if (child != UINT32_MAX) {
            query_quad(idx, child, vx0, vy0, vx1, vy1, sx, sy, out, max_out, count);
        }
    }
}

size_t project_query_visible(const ProjectIndex *idx, float vx, float vy, float vw, float vh,
                             float scale_x, float scale_y, uint32_t *out, size_t max_out) {
    if (!idx || !idx->quad_nodes || !out || max_out == 0 || vw <= 0.0f || vh <= 0.0f) return 0;
    size_t count = 0;
    query_quad(idx, 0, vx, vy, vx + vw, vy + vh, scale_x, scale_y, out, max_out, &count);
    return count;
}
