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

typedef struct {
    size_t row;
    size_t col;
    size_t len;
} NcSearchMatch;

NcSession* nc_session_new(const char* path);
void nc_session_free(NcSession* session);

uint64_t nc_total_lines(const NcSession* session);
uint64_t nc_total_bytes(const NcSession* session);
size_t nc_get_line(const NcSession* session, size_t row, char* out_buf, size_t max_len);
size_t nc_insert_char(NcSession* session, size_t row, size_t col, uint32_t codepoint);
void nc_insert_newline(NcSession* session, size_t row, size_t col, size_t* out_row, size_t* out_col);
void nc_backspace(NcSession* session, size_t row, size_t col, size_t* out_row, size_t* out_col);
size_t nc_extract_range(const NcSession* session, size_t r1, size_t c1, size_t r2, size_t c2, char* out_buf, size_t max_len);
void nc_delete_range(NcSession* session, size_t r1, size_t c1, size_t r2, size_t c2, size_t* out_row, size_t* out_col);
void nc_insert_text(NcSession* session, size_t row, size_t col, const char* text, size_t* out_row, size_t* out_col);
int nc_undo(NcSession* session, size_t cur_row, size_t cur_col, size_t* out_row, size_t* out_col);
int nc_redo(NcSession* session, size_t cur_row, size_t cur_col, size_t* out_row, size_t* out_col);
size_t nc_find_all(const NcSession* session, const char* query, NcSearchMatch* out_matches, size_t max_matches);
int nc_save(NcSession* session);

size_t nc_highlight_line(const NcSession* session, size_t row, uint8_t* out_kinds, size_t max_len);

NcPeriodSummary nc_query_stats(const NcSession* session, uint8_t period);
size_t nc_format_commas(uint64_t value, char* out_buf, size_t max_len);
size_t nc_format_bytes(uint64_t bytes, char* out_buf, size_t max_len);

#ifdef __cplusplus
}
#endif
