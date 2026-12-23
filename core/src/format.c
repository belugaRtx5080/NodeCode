#define _POSIX_C_SOURCE 200809L
#include "nodecode_core.h"
#include <stdio.h>
#include <string.h>
#include <time.h>

double now_ms(void) {
    struct timespec ts;
    clock_gettime(CLOCK_MONOTONIC, &ts);
    return (double)ts.tv_sec * 1000.0 + (double)ts.tv_nsec / 1000000.0;
}

void fmt_u64_spaced(uint64_t value, char *buf, size_t buf_size) {
    if (buf_size == 0) return;
    char raw[32];
    int len = snprintf(raw, sizeof(raw), "%llu", (unsigned long long)value);
    if (len <= 0) {
        buf[0] = '\0';
        return;
    }

    int spaces = (len - 1) / 3;
    int total_len = len + spaces;
    if ((size_t)total_len >= buf_size) {
        snprintf(buf, buf_size, "%s", raw);
        return;
    }

    buf[total_len] = '\0';
    int raw_idx = len - 1;
    int out_idx = total_len - 1;
    int group = 0;

    while (raw_idx >= 0) {
        buf[out_idx--] = raw[raw_idx--];
        group++;
        if (group == 3 && raw_idx >= 0) {
            buf[out_idx--] = ' ';
            group = 0;
        }
    }
}

void fmt_bytes_mb(uint64_t bytes, char *buf, size_t buf_size) {
    double mb = (double)bytes / (1024.0 * 1024.0);
    uint64_t whole = (uint64_t)mb;
    uint64_t frac = (uint64_t)((mb - (double)whole) * 100.0 + 0.5);
    if (frac >= 100) {
        whole += 1;
        frac = 0;
    }
    char whole_buf[32];
    fmt_u64_spaced(whole, whole_buf, sizeof(whole_buf));
    snprintf(buf, buf_size, "%s.%02llu MB", whole_buf, (unsigned long long)frac);
}

void fmt_ms(double ms, char *buf, size_t buf_size) {
    uint64_t whole = (uint64_t)ms;
    uint64_t frac = (uint64_t)((ms - (double)whole) * 100.0 + 0.5);
    if (frac >= 100) {
        whole += 1;
        frac = 0;
    }
    char whole_buf[32];
    fmt_u64_spaced(whole, whole_buf, sizeof(whole_buf));
    snprintf(buf, buf_size, "%s.%02llu ms", whole_buf, (unsigned long long)frac);
}
