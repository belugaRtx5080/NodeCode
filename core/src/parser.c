#include "nodecode_core.h"
#include <string.h>
#include <sys/mman.h>
#include <fcntl.h>
#include <unistd.h>

static uint32_t count_line_cols(const char *data, size_t start, size_t end) {
    uint32_t cols = 0;
    for (size_t k = start; k < end; k++) {
        unsigned char c = (unsigned char)data[k];
        if (c == '\r') continue;
        if ((c & 0xC0) != 0x80) {
            cols++;
            if (cols >= 240) break;
        }
    }
    return cols;
}

bool nodecode_count_file_lines(FileNode *node) {
    if (node->bytes == 0) return true;
    int fd = open(node->path, O_RDONLY);
    if (fd < 0) return true;
    char *data = mmap(NULL, node->bytes, PROT_READ, MAP_PRIVATE, fd, 0);
    close(fd);
    if (data == MAP_FAILED) return true;

    size_t check_len = node->bytes < 512 ? node->bytes : 512;
    if (memchr(data, '\0', check_len) != NULL) {
        munmap(data, node->bytes);
        return false;
    }

    bool in_block_comment = false;
    const char *cursor = data;
    const char *limit = data + node->bytes;
    while (cursor < limit) {
        const char *nl = memchr(cursor, '\n', (size_t)(limit - cursor));
        const char *line_end = nl ? nl : limit;
        const char *next = nl ? nl + 1 : limit;
        node->total_lines++;
        uint32_t cols = count_line_cols(data, (size_t)(cursor - data), (size_t)(line_end - data));
        if (cols > node->max_line_cols) node->max_line_cols = cols;

        const char *p = cursor;
        while (p < line_end && (*p == ' ' || *p == '\t' || *p == '\r')) p++;
        if (p == line_end) {
            node->blank_lines++;
            cursor = next;
            continue;
        }
        if (in_block_comment) {
            node->comment_lines++;
            for (const char *k = p; k + 1 < line_end; k++) {
                if (k[0] == '*' && k[1] == '/') {
                    in_block_comment = false;
                    break;
                }
            }
            cursor = next;
            continue;
        }
        if (p + 1 < line_end && p[0] == '/' && p[1] == '/') {
            node->comment_lines++;
            cursor = next;
            continue;
        }
        if (p[0] == '#') {
            node->comment_lines++;
            cursor = next;
            continue;
        }
        if (p + 1 < line_end && p[0] == '/' && p[1] == '*') {
            node->comment_lines++;
            in_block_comment = true;
            for (const char *k = p + 2; k + 1 < line_end; k++) {
                if (k[0] == '*' && k[1] == '/') {
                    in_block_comment = false;
                    break;
                }
            }
            cursor = next;
            continue;
        }
        node->code_lines++;
        cursor = next;
    }
    munmap(data, node->bytes);
    return true;
}
