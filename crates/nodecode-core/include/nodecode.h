#pragma once
#include <stdint.h>
#include <stddef.h>

#ifdef __cplusplus
extern "C" {
#endif

typedef struct NcSession NcSession;

typedef struct {
    uint64_t lines;
    uint64_t bytes;
    uint64_t saves;
} NcPeriodSummary;

// Lifecycle
NcSession* nc_session_new(const char* path);
void nc_session_free(NcSession* session);

// Buffer & Editing
uint64_t nc_total_lines(const NcSession* session);
uint64_t nc_total_bytes(const NcSession* session);
size_t nc_get_line(const NcSession* session, size_t row, char* out_buf, size_t max_len);
size_t nc_insert_char(NcSession* session, size_t row, size_t col, uint32_t codepoint);
void nc_insert_newline(NcSession* session, size_t row, size_t col, size_t* out_row, size_t* out_col);
void nc_backspace(NcSession* session, size_t row, size_t col, size_t* out_row, size_t* out_col);
int nc_save(NcSession* session);

// Syntax Highlighting (writes token kinds per byte: 0=Plain,1=Keyword,2=Type,3=Str,4=Num,5=Comment,6=Fn,7=Op)
size_t nc_highlight_line(const NcSession* session, size_t row, uint8_t* out_kinds, size_t max_len);

// Stats & Formatting (period: 0=24h, 1=7d, 2=30d, 3=AllTime)
NcPeriodSummary nc_query_stats(const NcSession* session, uint8_t period);
size_t nc_format_commas(uint64_t value, char* out_buf, size_t max_len);
size_t nc_format_bytes(uint64_t bytes, char* out_buf, size_t max_len);

#ifdef __cplusplus
}
#endif
