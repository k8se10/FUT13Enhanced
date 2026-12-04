/* FIFA 13's language table and the changes FUT13Enhanced makes to it.
 *
 * data\loc\locale.big holds data/loc/eng_us.db, a t3db table of
 * {text offset, key hash, key offset, 0} records followed by a block: a
 * Huffman tree, then the strings. The game keeps the records and the block in
 * memory as they are in the file and decompresses a string each time it is
 * wanted, so changing those bytes changes what is shown. Nothing on disk and
 * none of the game's code is touched. */
#ifndef FUT13ENHANCED_TEXT_H
#define FUT13ENHANCED_TEXT_H

#include <stddef.h>
#include <stdint.h>

#define MAX_TEXT 32768

typedef struct {
    uint8_t *file;          /* the database as read from locale.big */
    size_t file_len;
    const uint8_t *records; /* inside file */
    uint32_t rows, record_size;
    const uint8_t *block;   /* inside file */
    size_t block_len;
    uint64_t code[256];     /* Huffman code of each byte, first bit highest */
    uint8_t code_len[256];
} Table;

#define MAX_COPIES 8

typedef struct {
    unsigned in_place, moved, failed;
    /* One rewritten record of each copy changed, to tell whether it is still
     * there. */
    const uint8_t *mark[MAX_COPIES];
    uint32_t mark_value[MAX_COPIES];
    unsigned marks;
} Counts;

typedef void (*LogFn)(const char *format, ...);

/* Read the table out of locale.big. Returns 0 and logs why if it can't. */
int table_load(Table *t, const char *locale_big, LogFn log);
void table_free(Table *t);

/* Decompress the string at `off`. `long_form` has a two-byte length (text),
 * otherwise one byte (keys). Returns the length, or -1; `used` is how many
 * bytes the entry takes. */
int table_decode(const Table *t, const uint8_t *block, uint32_t off, int long_form,
                 char *out, size_t cap, size_t *used);

/* What FUT13Enhanced shows for the string `key`, whose text is `text`. Returns 1
 * and fills `out` if it changes. */
int text_change(const char *key, const char *text, char *out, size_t cap);

/* Find the game's copy of the table in this process and change it. Returns 1
 * once done, 0 if the game has not loaded it (or, with `require_link`, has not
 * linked its two halves yet). */
int patch_memory(const Table *t, int require_link, LogFn log, Counts *counts);

/* 1 while every copy changed still holds the change. The game loads its text
 * again at times, and the new copy has the original wording. */
int patch_intact(const Counts *counts);

#endif
