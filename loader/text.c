#include <windows.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include "messages.h"
#include "text.h"

#define DB_NAME "data/loc/eng_us.db"
#define RECORD_SIZE 16
#define ARENA_SIZE 0x20000

static uint32_t le32(const uint8_t *p) { return p[0] | p[1] << 8 | p[2] << 16 | (uint32_t)p[3] << 24; }
static uint32_t be32(const uint8_t *p) { return (uint32_t)p[0] << 24 | p[1] << 16 | p[2] << 8 | p[3]; }

/* ---- reading the file ---------------------------------------------------- */

static int walk_tree(Table *t, unsigned node, uint64_t code, unsigned len, size_t limit) {
    if (len >= 56 || (size_t)node * 4 + 4 > limit) return 0;
    for (unsigned bit = 0; bit < 2; bit++) {
        uint8_t child = t->block[node * 4 + 2 * bit], leaf = t->block[node * 4 + 2 * bit + 1];
        uint64_t next = code << 1 | bit;
        if (child) {
            if (!walk_tree(t, child, next, len + 1, limit)) return 0;
        } else if (!t->code_len[leaf]) {
            t->code[leaf] = next;
            t->code_len[leaf] = (uint8_t)(len + 1);
        }
    }
    return 1;
}

static int parse_db(Table *t) {
    const uint8_t *d = t->file;
    size_t n = t->file_len;
    if (n < 64 || memcmp(d, "DB\0\x08", 4)) return 0;
    uint32_t tables = le32(d + 16);
    if (tables < 1 || tables > 64) return 0;
    size_t base = 24 + (size_t)tables * 8 + 4;
    /* The strings are the first table. */
    size_t at = base + le32(d + 24 + 4);
    if (at + 36 > n) return 0;
    t->record_size = le32(d + at + 4);
    t->rows = d[at + 18] | d[at + 19] << 8;
    size_t pos = at + 36 + (size_t)d[at + 24] * 16;
    if (t->record_size != RECORD_SIZE || t->rows < 1000) return 0;
    size_t block = pos + (size_t)t->rows * RECORD_SIZE;
    if (block + 4096 > n) return 0;
    t->records = d + pos;
    t->block = d + block;
    t->block_len = n - block;
    /* The tree ends where the first string starts. */
    uint32_t tree = 0xFFFFFFFF;
    for (uint32_t r = 0; r < t->rows; r++) {
        uint32_t text = le32(t->records + r * RECORD_SIZE), key = le32(t->records + r * RECORD_SIZE + 8);
        if (text < tree) tree = text;
        if (key < tree) tree = key;
    }
    if (tree > 2048 || !walk_tree(t, 0, 0, 0, tree)) return 0;
    /* The block ends with its last string. The file has a few bytes after
     * that which the game's copy does not keep. */
    char *out = malloc(MAX_TEXT);
    if (!out) return 0;
    size_t end = 0, used;
    for (uint32_t r = 0; r < t->rows; r++) {
        const uint8_t *record = t->records + (size_t)r * RECORD_SIZE;
        uint32_t text = le32(record), key = le32(record + 8);
        if (table_decode(t, t->block, text, 1, out, MAX_TEXT, &used) >= 0 && text + used > end) end = text + used;
        if (table_decode(t, t->block, key, 0, out, MAX_TEXT, &used) >= 0 && key + used > end) end = key + used;
    }
    free(out);
    t->block_len = end;
    return end >= 4096;
}

int table_load(Table *t, const char *locale_big, LogFn log) {
    memset(t, 0, sizeof *t);
    FILE *f = fopen(locale_big, "rb");
    if (!f) {
        log("cannot open %s", locale_big);
        return 0;
    }
    uint8_t head[16];
    uint8_t *index = NULL;
    int ok = 0;
    if (fread(head, 1, 16, f) == 16 && (!memcmp(head, "BIG4", 4) || !memcmp(head, "BIGF", 4))) {
        uint32_t count = be32(head + 8), size = be32(head + 12);
        if (size > 16 && size < 1 << 24 && (index = malloc(size - 16)) && fread(index, 1, size - 16, f) == size - 16) {
            size_t p = 0, end = size - 16;
            for (uint32_t i = 0; i < count && p + 9 <= end; i++) {
                uint32_t off = be32(index + p), len = be32(index + p + 4);
                const char *name = (const char *)index + p + 8;
                size_t name_len = strnlen(name, end - p - 8);
                p += 8 + name_len + 1;
                if (name_len != strlen(DB_NAME) || memcmp(name, DB_NAME, name_len)) continue;
                if (len > 1 << 24) break;
                /* Its own pages, so the search can pass them over. */
                t->file = VirtualAlloc(NULL, len, MEM_COMMIT | MEM_RESERVE, PAGE_READWRITE);
                t->file_len = len;
                ok = t->file && !fseek(f, off, SEEK_SET) && fread(t->file, 1, len, f) == len && parse_db(t);
                break;
            }
        }
    }
    free(index);
    fclose(f);
    if (!ok) {
        log("%s holds no readable %s", locale_big, DB_NAME);
        table_free(t);
    }
    return ok;
}

void table_free(Table *t) {
    if (t->file) VirtualFree(t->file, 0, MEM_RELEASE);
    memset(t, 0, sizeof *t);
}

/* ---- strings ------------------------------------------------------------- */

int table_decode(const Table *t, const uint8_t *block, uint32_t off, int long_form,
                 char *out, size_t cap, size_t *used) {
    if (off >= t->block_len) return -1;
    size_t at = off, length;
    if (long_form) {
        if (at + 2 > t->block_len) return -1;
        length = block[at] << 8 | block[at + 1];
        at += 2;
    } else {
        length = block[at++];
    }
    if (length >= cap) return -1;
    size_t done = 0;
    unsigned node = 0;
    while (done < length) {
        if (at >= t->block_len) return -1;
        uint8_t byte = block[at++];
        for (int b = 7; b >= 0 && done < length; b--) {
            unsigned bit = byte >> b & 1;
            uint8_t child = block[node * 4 + 2 * bit], leaf = block[node * 4 + 2 * bit + 1];
            if (child) {
                node = child;
            } else {
                out[done++] = (char)leaf;
                node = 0;
            }
        }
    }
    out[done] = 0;
    if (used) *used = at - off;
    return (int)done;
}

/* The compressed form of `text` with its two-byte length. Returns its size,
 * or 0 if the table has no code for one of its bytes. */
static size_t encode(const Table *t, const char *text, uint8_t *out, size_t cap) {
    size_t length = strlen(text), at = 2;
    if (length > 0xFFFF || cap < 2) return 0;
    out[0] = (uint8_t)(length >> 8);
    out[1] = (uint8_t)length;
    unsigned filled = 0;
    uint8_t byte = 0;
    for (size_t i = 0; i < length; i++) {
        uint8_t c = (uint8_t)text[i];
        if (!t->code_len[c]) return 0;
        for (int b = t->code_len[c] - 1; b >= 0; b--) {
            byte = (uint8_t)(byte << 1 | (t->code[c] >> b & 1));
            if (++filled == 8) {
                if (at >= cap) return 0;
                out[at++] = byte;
                filled = 0;
                byte = 0;
            }
        }
    }
    if (filled) {
        if (at >= cap) return 0;
        out[at++] = (uint8_t)(byte << (8 - filled));
    }
    return at;
}

static int letter(char c) { return (c >= 'a' && c <= 'z') || (c >= 'A' && c <= 'Z'); }

/* Replace every `from` in `text`. With `word`, only where it stands alone. */
static int replace(char *text, size_t cap, const char *from, const char *to, int word) {
    size_t from_len = strlen(from), to_len = strlen(to);
    int changed = 0;
    char *p = text;
    while ((p = strstr(p, from)) != NULL) {
        if (word && ((p > text && letter(p[-1])) || letter(p[from_len]))) {
            p += from_len;
            continue;
        }
        size_t rest = strlen(p + from_len) + 1;
        if ((size_t)(p - text) + to_len + rest > cap) break;
        memmove(p + to_len, p + from_len, rest);
        memcpy(p, to, to_len);
        p += to_len;
        changed = 1;
    }
    return changed;
}

int text_change(const char *key, const char *text, char *out, size_t cap) {
    for (size_t i = 0; i < sizeof MESSAGES / sizeof *MESSAGES; i++) {
        if (!strcmp(key, MESSAGES[i].key)) {
            strncpy(out, MESSAGES[i].text, cap - 1);
            out[cap - 1] = 0;
            return strcmp(out, text) != 0;
        }
    }
    if (strlen(text) >= cap) return 0;
    strcpy(out, text);
    int changed = 0;
    for (size_t i = 0; i < sizeof NAMES / sizeof *NAMES; i++)
        changed |= replace(out, cap, NAMES[i].from, NAMES[i].to, 0);
    if (strstr(out, "Origin") || strstr(out, "ORIGIN")) {
        /* "Origin Account (EA)": the bracket goes with the name. */
        changed |= replace(out, cap, " (EA)", "", 0);
        changed |= replace(out, cap, "Origin", "OfficialK8", 1);
        changed |= replace(out, cap, "ORIGIN", "OFFICIALK8", 1);
    }
    return changed;
}

/* ---- the game's copy ----------------------------------------------------- */

static int readable(const MEMORY_BASIC_INFORMATION *m) {
    DWORD p = m->Protect & 0xFF;
    /* Data the process allocated: the images of the exe and its DLLs are
     * never looked into. */
    return m->State == MEM_COMMIT && m->Type == MEM_PRIVATE && !(m->Protect & (PAGE_GUARD | PAGE_NOACCESS)) &&
           (p == PAGE_READWRITE || p == PAGE_READONLY);
}

/* Addresses, four bytes aligned, where `len` bytes equal `want`. `skip` is
 * our own copy of the file. */
static unsigned find(const void *want, size_t len, const Table *skip, uint8_t **out, unsigned max) {
    SYSTEM_INFO info;
    GetSystemInfo(&info);
    uint8_t *p = info.lpMinimumApplicationAddress;
    uint32_t first = le32(want);
    unsigned found = 0;
    MEMORY_BASIC_INFORMATION m;
    while (found < max && p < (uint8_t *)info.lpMaximumApplicationAddress && VirtualQuery(p, &m, sizeof m)) {
        uint8_t *base = m.BaseAddress, *end = base + m.RegionSize;
        if (readable(&m) && m.RegionSize >= len && !(skip->file >= base && skip->file < end)) {
            __try {
                for (uint8_t *q = base; q + len <= end && found < max; q += 4) {
                    if (*(const uint32_t *)q == first && !memcmp(q, want, len) && q != want) out[found++] = q;
                }
            } __except (EXCEPTION_EXECUTE_HANDLER) {
                /* Freed while we looked. */
            }
        }
        if (end <= p) break;
        p = end;
    }
    return found;
}

static int write_bytes(uint8_t *at, const void *bytes, size_t len) {
    DWORD old;
    if (!VirtualProtect(at, len, PAGE_READWRITE, &old)) return 0;
    memcpy(at, bytes, len);
    VirtualProtect(at, len, old, &old);
    return 1;
}

/* Room for strings that outgrow their place. Their offsets are counted from
 * the block, so it is taken from above it. */
static uint8_t *arena_above(const uint8_t *block) {
    uintptr_t from = ((uintptr_t)block + 0x200000) & ~(uintptr_t)0xFFFF;
    for (uintptr_t a = from; a > (uintptr_t)block && a - (uintptr_t)block < 0x7F000000; a += 0x100000) {
        uint8_t *got = VirtualAlloc((void *)a, ARENA_SIZE, MEM_COMMIT | MEM_RESERVE, PAGE_READWRITE);
        if (got) return got;
    }
    return NULL;
}

/* The room used for `block` last time, if it is still within reach, or new
 * room. Every pass writes the same strings in the same order, so sharing it
 * between copies, past or present, changes nothing in it. */
static uint8_t *arena_for(const uint8_t *block) {
    static uint8_t *made[MAX_COPIES];
    unsigned i = 0;
    for (; i < MAX_COPIES && made[i]; i++)
        if (made[i] > block && (uintptr_t)(made[i] - block) < 0x7F000000) return made[i];
    uint8_t *got = arena_above(block);
    if (got && i < MAX_COPIES) made[i] = got;
    return got;
}

int patch_intact(const Counts *counts) {
    for (unsigned i = 0; i < counts->marks; i++) {
        __try {
            if (le32(counts->mark[i]) != counts->mark_value[i]) return 0;
        } __except (EXCEPTION_EXECUTE_HANDLER) {
            return 0;
        }
    }
    return counts->marks > 0;
}

int patch_memory(const Table *t, int require_link, LogFn log, Counts *counts) {
    uint8_t *records[MAX_COPIES], *blocks[MAX_COPIES], *refs[64];
    size_t records_len = (size_t)t->rows * RECORD_SIZE;
    unsigned n_records = find(t->records, records_len, t, records, MAX_COPIES);
    if (!n_records) return 0;
    unsigned found_blocks = find(t->block, 1024, t, blocks, MAX_COPIES), n_blocks = 0;
    /* Only those read in full. */
    for (unsigned b = 0; b < found_blocks; b++) {
        __try {
            if (!memcmp(blocks[b] + t->block_len - 64, t->block + t->block_len - 64, 64)) blocks[n_blocks++] = blocks[b];
        } __except (EXCEPTION_EXECUTE_HANDLER) {
        }
    }
    if (!n_blocks) return 0;

    /* The table object holds the records' address and then the block's. That
     * says whose records a moved string must be written into. */
    uint8_t *paired[MAX_COPIES] = { 0 };
    for (unsigned r = 0; r < n_records; r++) {
        uint32_t address = (uint32_t)(uintptr_t)records[r];
        unsigned n = find(&address, 4, t, refs, 64);
        for (unsigned i = 0; i < n && !paired[r]; i++) {
            __try {
                uint8_t *next = *(uint8_t **)(refs[i] + 4);
                for (unsigned b = 0; b < n_blocks; b++)
                    if (next == blocks[b]) paired[r] = next;
            } __except (EXCEPTION_EXECUTE_HANDLER) {
            }
        }
    }
    unsigned linked = 0;
    for (unsigned r = 0; r < n_records; r++) linked += paired[r] != NULL;
    if (require_link && !linked) return 0;
    for (unsigned r = 0; r < n_records; r++) log("records at %p, their text at %p", records[r], paired[r]);

    uint8_t *arena[MAX_COPIES] = { 0 };
    size_t used_arena[MAX_COPIES] = { 0 };
    for (unsigned r = 0; r < n_records; r++)
        if (paired[r]) arena[r] = arena_for(paired[r]);
    int marked[MAX_COPIES] = { 0 };

    char *key = malloc(MAX_TEXT), *text = malloc(MAX_TEXT), *changed = malloc(MAX_TEXT);
    uint8_t *packed = malloc(MAX_TEXT);
    if (!key || !text || !changed || !packed) return 0;
    for (uint32_t row = 0; row < t->rows; row++) {
        const uint8_t *record = t->records + (size_t)row * RECORD_SIZE;
        uint32_t off = le32(record), key_off = le32(record + 8);
        size_t old_size;
        if (table_decode(t, t->block, off, 1, text, MAX_TEXT, &old_size) < 0) continue;
        if (table_decode(t, t->block, key_off, 0, key, MAX_TEXT, NULL) < 0) key[0] = 0;
        if (!text_change(key, text, changed, MAX_TEXT)) continue;
        size_t size = encode(t, changed, packed, MAX_TEXT);
        if (!size) {
            log("cannot write the text for %s", key);
            counts->failed++;
            continue;
        }
        if (size <= old_size) {
            /* Every copy, each only if it still holds what the file does. A
             * string two keys share is already done the second time. */
            int wrote = 0;
            for (unsigned b = 0; b < n_blocks; b++)
                if (!memcmp(blocks[b] + off, t->block + off, old_size)) wrote |= write_bytes(blocks[b] + off, packed, size);
            counts->in_place += wrote;
            continue;
        }
        int moved = 0;
        for (unsigned r = 0; r < n_records; r++) {
            if (!arena[r] || used_arena[r] + size > ARENA_SIZE) continue;
            uint8_t *place = arena[r] + used_arena[r];
            uint32_t new_off = (uint32_t)(place - paired[r]);
            memcpy(place, packed, size);
            used_arena[r] += size;
            uint8_t *record_at = records[r] + (size_t)row * RECORD_SIZE;
            if (!write_bytes(record_at, &new_off, 4)) continue;
            moved = 1;
            if (!marked[r] && counts->marks < MAX_COPIES) {
                marked[r] = 1;
                counts->mark[counts->marks] = record_at;
                counts->mark_value[counts->marks++] = new_off;
            }
        }
        if (moved) {
            counts->moved++;
        } else {
            log("no room for the text of %s", key);
            counts->failed++;
        }
    }
    free(key);
    free(text);
    free(changed);
    free(packed);
    return 1;
}
