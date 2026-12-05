/* Stands in for the game: holds the language table the way fifa13.exe does,
 * loads the built dinput8.dll from beside itself, reads the strings back, and
 * talks to the server the DLL starts.
 *
 *     build\test.exe "<game folder>\data\loc\locale.big"
 *
 * Only reads the game's files. The server it starts keeps its files in
 * build\test-home, not with your club; stop any other copy of it first. */
#define COBJMACROS
#define CINTERFACE
#include <winsock2.h>
#include <ws2tcpip.h>
#include <windows.h>
#include <psapi.h>
#include <d3d9.h>
#pragma comment(lib, "d3d9.lib")
#include <stdarg.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include "icon.h"
#include "points.h"
#include "text.h"

static void say(const char *format, ...) {
    va_list args;
    va_start(args, format);
    vprintf(format, args);
    va_end(args);
    putchar('\n');
}

static uint32_t le32(const uint8_t *p) { return p[0] | p[1] << 8 | p[2] << 16 | (uint32_t)p[3] << 24; }

/* A stand-in for the game drawing its icon: a texture of our own, green, is
 * given to SetTexture and read back. Returns the number of failures. */
static int icon_test(void) {
    static uint32_t green[16 * 16];
    for (int i = 0; i < 16 * 16; i++) green[i] = i % 2 ? 0xFF10A020 : 0xFF808080;
    Icon ours = { 16, 16, D3DFMT_A8R8G8B8, icon_hash(green, 64, 64, 16), "test" };
    if (!icon_install(say, &ours)) return 1;
    IDirect3D9 *api = Direct3DCreate9(D3D_SDK_VERSION);
    HWND window = CreateWindowExA(0, "STATIC", "", WS_POPUP, 0, 0, 8, 8, NULL, NULL, NULL, NULL);
    D3DPRESENT_PARAMETERS p = { 0 };
    p.Windowed = TRUE;
    p.SwapEffect = D3DSWAPEFFECT_DISCARD;
    p.hDeviceWindow = window;
    IDirect3DDevice9 *device = NULL;
    IDirect3D9_CreateDevice(api, 0, D3DDEVTYPE_HAL, window, D3DCREATE_SOFTWARE_VERTEXPROCESSING, &p, &device);
    IDirect3DTexture9 *texture = NULL;
    D3DLOCKED_RECT lock;
    if (!device || FAILED(IDirect3DDevice9_CreateTexture(device, 16, 16, 1, 0, D3DFMT_A8R8G8B8, D3DPOOL_MANAGED, &texture, NULL))) return 1;
    IDirect3DTexture9_LockRect(texture, 0, &lock, NULL, 0);
    for (int y = 0; y < 16; y++) memcpy((uint8_t *)lock.pBits + y * lock.Pitch, green + y * 16, 64);
    IDirect3DTexture9_UnlockRect(texture, 0);
    int wrong = 0;
    wrong += FAILED(IDirect3DDevice9_SetTexture(device, 0, (IDirect3DBaseTexture9 *)texture));
    wrong += FAILED(IDirect3DDevice9_SetTexture(device, 0, (IDirect3DBaseTexture9 *)texture)); /* once only */
    IDirect3DTexture9_LockRect(texture, 0, &lock, NULL, D3DLOCK_READONLY);
    uint32_t grey = ((uint32_t *)lock.pBits)[0], now = ((uint32_t *)lock.pBits)[1];
    IDirect3DTexture9_UnlockRect(texture, 0);
    wrong += grey != 0xFF808080;
    wrong += (now & 0xFF) != 0xA0 || (now >> 8 & 0xFF) >= 0xA0;
    printf("icon stand-in: %08X became %08X, %d wrong\n", 0xFF10A020u, now, wrong);
    return wrong;
}

/* A stand-in card library: the getter's first bytes, a store and a data
 * manager at the places the loader looks. Returns the number of failures. */
static int points_test(void) {
    static const uint8_t original[] = { GETTER_BYTES };
    uint8_t *library = VirtualAlloc(NULL, 0x1B0000, MEM_COMMIT | MEM_RESERVE, PAGE_EXECUTE_READWRITE);
    static uint8_t store[0x200], manager[0xD00];
    typedef unsigned long long(__fastcall * Getter)(void *, void *);
    int wrong = 0;
    if (!library) return 1;
    wrong += points_install(library, say) != -1; /* other bytes: left alone */
    memcpy(library + CARDS_GETTER, original, sizeof original);
    wrong += points_install(library, say) != 1;
    wrong += points_install(library, say) != 0;
    Getter getter = (Getter)(library + CARDS_GETTER);
    wrong += getter(store, NULL) != 0; /* no data manager yet */
    *(uint8_t **)(library + CARDS_MANAGER) = manager;
    *(uint8_t **)(library + CARDS_STORE) = store;
    *(int *)(manager + MANAGER_POINTS) = 2500;
    wrong += getter(store, NULL) != 2500;
    wrong += *(unsigned long long *)(store + STORE_BALANCE) != 2500;
    *(int *)(manager + MANAGER_POINTS) = 2400;
    points_sync(library);
    wrong += *(unsigned long long *)(store + STORE_BALANCE) != 2400;
    printf("Ball Points stand-in: %d wrong\n", wrong);
    return wrong;
}

/* Every string, read back from a stand-in as the game would read it. */
static unsigned verify(const Table *t, const uint8_t *records, const uint8_t *block, unsigned *changed_out,
                       int *shown_out) {
    static const char *const KEYS[] = {
        "ENTER_FUT_POPUP_PROBLEM", "OSDK_BLAZE_SERVER_ERROR", "FUT_EASERVER_OPERATION_FAIL",
        "OSDK_LOST_CON", "OSDK_SIGNIN_REQUIRED", "TXT_SIGN_IN_TITLE", "STORE_ERROR_DOWNLOADING",
    };
    static char key[MAX_TEXT], text[MAX_TEXT], want[MAX_TEXT], now[MAX_TEXT];
    unsigned wrong = 0, changed = 0;
    int shown = 0;
    for (uint32_t r = 0; r < t->rows; r++) {
        const uint8_t *before = t->records + r * t->record_size;
        if (table_decode(t, t->block, le32(before), 1, text, MAX_TEXT, NULL) < 0) continue;
        if (table_decode(t, t->block, le32(before + 8), 0, key, MAX_TEXT, NULL) < 0) key[0] = 0;
        const char *expect = text_change(key, text, want, MAX_TEXT) ? want : text;
        changed += expect == want;
        /* Read the way the game does: the record's offset from the block,
         * which a moved string has beyond the block's end. */
        uint32_t off = le32(records + r * t->record_size);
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
                if (shown_out) printf("%s: %s\n", key, now);
                shown++;
            }
    }
    if (changed_out) *changed_out = changed;
    if (shown_out) *shown_out = shown;
    return wrong;
}

/* A connection to the server on this PC, or INVALID_SOCKET. */
static SOCKET connect_to(unsigned short port) {
    SOCKET s = socket(AF_INET, SOCK_STREAM, 0);
    struct sockaddr_in at = { 0 };
    at.sin_family = AF_INET;
    at.sin_port = htons(port);
    at.sin_addr.s_addr = htonl(INADDR_LOOPBACK);
    if (s != INVALID_SOCKET && connect(s, (struct sockaddr *)&at, sizeof at)) {
        closesocket(s);
        s = INVALID_SOCKET;
    }
    return s;
}

static int is_here(const struct in_addr *a) { return a->s_addr == htonl(INADDR_LOOPBACK); }

/* EA's names lead here, and the server inside the DLL answers. Returns the
 * number of failures. */
static int server_test(void) {
    int wrong = 0;
    WSADATA data;
    WSAStartup(MAKEWORD(2, 2), &data);
    struct hostent *host = gethostbyname("gosredirector.stest.ea.com");
    wrong += !host || !is_here((struct in_addr *)host->h_addr_list[0]);
    ADDRINFOA hints = { 0 }, *found = NULL;
    hints.ai_family = AF_INET;
    wrong += getaddrinfo("gosredirector.scert.ea.com", "42127", &hints, &found) != 0 || !found ||
             !is_here(&((struct sockaddr_in *)found->ai_addr)->sin_addr);
    if (found) freeaddrinfo(found);
    printf("EA names: %d wrong\n", wrong);

    static const unsigned short PORTS[] = { 42127, 10041 };
    for (int i = 0; i < 2; i++) {
        SOCKET s = connect_to(PORTS[i]);
        printf("port %u: %s\n", PORTS[i], s == INVALID_SOCKET ? "NOT listening" : "listening");
        if (s == INVALID_SOCKET) wrong++;
        else closesocket(s);
    }
    static const char REQUEST[] = "GET /fut/futBoot.xml HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n";
    static char reply[4096];
    int length = 0, got;
    SOCKET s = connect_to(80);
    if (s != INVALID_SOCKET) {
        send(s, REQUEST, (int)sizeof REQUEST - 1, 0);
        DWORD wait = 3000;
        setsockopt(s, SOL_SOCKET, SO_RCVTIMEO, (const char *)&wait, sizeof wait);
        while (length < (int)sizeof reply - 1 && (got = recv(s, reply + length, (int)sizeof reply - 1 - length, 0)) > 0) length += got;
        closesocket(s);
    }
    reply[length] = 0;
    int served = strstr(reply, " 200 ") && strstr(reply, "<FutCfg>");
    printf("boot config over HTTP: %s\n", served ? "served" : "NOT served");
    return wrong + !served;
}

static void memory(const char *when) {
    PROCESS_MEMORY_COUNTERS_EX m = { 0 };
    if (GetProcessMemoryInfo(GetCurrentProcess(), (PROCESS_MEMORY_COUNTERS *)&m, sizeof m))
        printf("memory %s: %u KB private\n", when, (unsigned)(m.PrivateUsage / 1024));
}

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
    SetEnvironmentVariableA("FUT13ENHANCED_LOCALE", argv[1]);
    /* The server reads the game's files from where the argument points, and
     * keeps its own in a folder of the test's. */
    char game[MAX_PATH], home[MAX_PATH];
    snprintf(game, sizeof game, "%s", argv[1]);
    for (int i = 0; i < 3; i++) {
        char *slash = strrchr(game, '\\');
        if (slash) *slash = 0;
    }
    SetEnvironmentVariableA("FIFA13_GAME_DIR", game);
    GetModuleFileNameA(NULL, home, sizeof home);
    snprintf(strrchr(home, '\\'), 16, "\\test-home");
    SetEnvironmentVariableA("FUT13ENHANCED_HOME", home);
    memory("before the DLL");
    if (!LoadLibraryA("dinput8.dll")) return 3;

    Sleep(6000);
    memory("with the DLL running");
    if (!table_load(&t, argv[1], say) || t.rows != rows) return 4;

    unsigned changed = 0;
    int shown = 0;
    unsigned wrong = verify(&t, records, block, &changed, &shown);
    printf("%u strings should change, %u read back wrong, %d samples\n", changed, wrong, shown);

    /* The game loads its text again: a new copy, and the old one gone. */
    uint8_t *records2 = VirtualAlloc(NULL, records_len, MEM_COMMIT | MEM_RESERVE, PAGE_READWRITE);
    uint8_t *block2 = VirtualAlloc(NULL, t.block_len + after, MEM_COMMIT | MEM_RESERVE, PAGE_READWRITE);
    uint32_t *object2 = VirtualAlloc(NULL, 4096, MEM_COMMIT | MEM_RESERVE, PAGE_READWRITE);
    memcpy(block2, t.block, t.block_len);
    for (size_t i = 0; i < after; i++) block2[t.block_len + i] = (uint8_t)~t.block[t.block_len + i];
    memcpy(records2, t.records, records_len);
    table_free(&t);
    memset(object, 0, 8);
    memset(records, 0, records_len);
    object2[0] = (uint32_t)(uintptr_t)records2;
    object2[1] = (uint32_t)(uintptr_t)block2;
    Sleep(4000);
    if (!table_load(&t, argv[1], say)) return 4;
    unsigned changed2 = 0;
    unsigned wrong2 = verify(&t, records2, block2, &changed2, NULL);
    printf("reloaded copy: %u strings should change, %u read back wrong\n", changed2, wrong2);
    wrong += wrong2;

    /* DirectInput still reaches Windows. */
    typedef HRESULT(WINAPI * Create)(HINSTANCE, DWORD, REFIID, LPVOID *, void *);
    Create create = (Create)GetProcAddress(GetModuleHandleA("dinput8.dll"), "DirectInput8Create");
    static const GUID IID_A = { 0xBF798030, 0x483A, 0x4DA2, { 0xAA, 0x99, 0x5D, 0x64, 0xED, 0x36, 0x97, 0x00 } };
    void *input = NULL;
    HRESULT result = create ? create(GetModuleHandleA(NULL), 0x0800, &IID_A, &input, NULL) : E_FAIL;
    printf("DirectInput8Create: 0x%08lX\n", (unsigned long)result);
    int failed = points_test();
    failed += icon_test();
    failed += server_test();
    return wrong || !changed || result != S_OK || failed;
}
