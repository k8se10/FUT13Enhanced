/* Stands in for the game: holds the language table the way fifa13.exe does,
 * loads the built dinput8.dll from beside itself, and reads the strings back.
 *
 *     build\test.exe "<game folder>\data\loc\locale.big"
 *
 * Only reads the file. */
#include <windows.h>
#include <stdarg.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include "text.h"

static void say(const char *format, ...) {
    va_list args;
    va_start(args, format);
    vprintf(format, args);
    va_end(args);
    putchar('\n');
}

static uint32_t le32(const uint8_t *p) { return p[0] | p[1] << 8 | p[2] << 16 | (uint32_t)p[3] << 24; }

int main(int argc, char **argv) {
    Table t;
    if (argc != 2 || !table_load(&t, argv[1], say)) return 2;
    size_t records_len = (size_t)t.rows * t.record_size;
    uint8_t *records = VirtualAlloc(NULL, records_len, MEM_COMMIT | MEM_RESERVE, PAGE_READWRITE);
    /* The file's block, with other bytes after its last string, as the game's
     * copy has. */
    size_t after = t.file_len - (size_t)(t.block - t.file) - t.block_len;
    uint8_t *block = VirtualAlloc(NULL, t.block_len + after, MEM_COMMIT | MEM_RESERVE, PAGE_READWRITE);
    uint32_t *object = VirtualAlloc(NULL, 4096, MEM_COMMIT | MEM_RESERVE, PAGE_READWRITE);
    memcpy(records, t.records, records_len);
    memcpy(block, t.block, t.block_len);
    for (size_t i = 0; i < after; i++) block[t.block_len + i] = (uint8_t)~t.block[t.block_len + i];
    printf("%u bytes after the last string differ in the stand-in\n", (unsigned)after);
    object[0] = (uint32_t)(uintptr_t)records;
    object[1] = (uint32_t)(uintptr_t)block;

    /* Our own copy would be one more for the DLL to find: drop it until it
     * has done its work. */
    uint32_t rows = t.rows;
    table_free(&t);
    SetEnvironmentVariableA("FUT13SP_LOCALE", argv[1]);
    if (!LoadLibraryA("dinput8.dll")) return 3;

    static const char *const KEYS[] = {
        "ENTER_FUT_POPUP_PROBLEM", "OSDK_BLAZE_SERVER_ERROR", "FUT_EASERVER_OPERATION_FAIL",
        "OSDK_LOST_CON", "OSDK_SIGNIN_REQUIRED", "TXT_SIGN_IN_TITLE", "STORE_ERROR_DOWNLOADING",
    };
    Sleep(6000);
    if (!table_load(&t, argv[1], say) || t.rows != rows) return 4;

    static char key[MAX_TEXT], text[MAX_TEXT], want[MAX_TEXT], now[MAX_TEXT];
    unsigned wrong = 0, changed = 0;
    int shown = 0;
    for (uint32_t r = 0; r < t.rows; r++) {
        const uint8_t *before = t.records + r * t.record_size;
        if (table_decode(&t, t.block, le32(before), 1, text, MAX_TEXT, NULL) < 0) continue;
        if (table_decode(&t, t.block, le32(before + 8), 0, key, MAX_TEXT, NULL) < 0) key[0] = 0;
        const char *expect = text_change(key, text, want, MAX_TEXT) ? want : text;
        changed += expect == want;
        /* Read the way the game does: the record's offset from the block,
         * which a moved string has beyond the block's end. */
        uint32_t off = le32(records + r * t.record_size);
        const uint8_t *at = block + off;
        size_t length = at[0] << 8 | at[1], done = 0;
        unsigned node = 0;
        for (const uint8_t *p = at + 2; done < length; p++) {
            for (int b = 7; b >= 0 && done < length; b--) {
                unsigned bit = *p >> b & 1;
                if (block[node * 4 + 2 * bit]) {
                    node = block[node * 4 + 2 * bit];
                } else {
                    now[done++] = (char)block[node * 4 + 2 * bit + 1];
                    node = 0;
                }
            }
        }
        now[done] = 0;
        if (strcmp(now, expect)) {
            if (wrong++ < 5) printf("WRONG %s: \"%.80s\" not \"%.80s\"\n", key, now, expect);
        }
        for (size_t k = 0; k < sizeof KEYS / sizeof *KEYS; k++)
            if (!strcmp(key, KEYS[k])) {
                printf("%s: %s\n", key, now);
                shown++;
            }
    }
    printf("%u strings should change, %u read back wrong, %d samples\n", changed, wrong, shown);

    /* DirectInput still reaches Windows. */
    typedef HRESULT(WINAPI * Create)(HINSTANCE, DWORD, REFIID, LPVOID *, void *);
    Create create = (Create)GetProcAddress(GetModuleHandleA("dinput8.dll"), "DirectInput8Create");
    static const GUID IID_A = { 0xBF798030, 0x483A, 0x4DA2, { 0xAA, 0x99, 0x5D, 0x64, 0xED, 0x36, 0x97, 0x00 } };
    void *input = NULL;
    HRESULT result = create ? create(GetModuleHandleA(NULL), 0x0800, &IID_A, &input, NULL) : E_FAIL;
    printf("DirectInput8Create: 0x%08lX\n", (unsigned long)result);
    return wrong || !changed || result != S_OK;
}
