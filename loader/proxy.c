/* FUT13Enhanced's loader: a dinput8.dll placed beside fifa13.exe, and all a
 * player installs. It hands every DirectInput call to Windows' own copy and,
 * on threads of its own, runs the local server inside the game, answers the
 * game's lookups of EA's servers with this PC, and changes the game's text
 * once the game has loaded it. */
#include <windows.h>
#include <stdarg.h>
#include <stdio.h>
#include <string.h>

#include "icon.h"
#include "net.h"
#include "points.h"
#include "text.h"

#define WAIT_MS 1000
#define TRIES 600       /* ten minutes */
#define LINK_TRIES 20   /* how long to wait for the table to be linked */
#define WATCH_MS 250    /* how often the changed text is checked */
#define POINTS_MS 250   /* how often the card library is looked at */

/* The server (server/blaze, a Rust library linked into this DLL). It runs on
 * the calling thread and returns only if it can't start. */
int fut13_server_run(const wchar_t *game_dir);

static HMODULE real;
static char folder[MAX_PATH];
static wchar_t game_dir[MAX_PATH];
static wchar_t log_path[MAX_PATH];

static void say(const char *format, ...) {
    FILE *f = _wfopen(log_path, L"a");
    if (!f) return;
    SYSTEMTIME now;
    GetLocalTime(&now);
    fprintf(f, "[%02d:%02d:%02d] ", now.wHour, now.wMinute, now.wSecond);
    va_list args;
    va_start(args, format);
    vfprintf(f, format, args);
    va_end(args);
    fputc('\n', f);
    fclose(f);
}

static DWORD WINAPI change_text(LPVOID unused) {
    (void)unused;
    char locale[MAX_PATH + 32];
    if (!GetEnvironmentVariableA("FUT13ENHANCED_LOCALE", locale, sizeof locale))
        snprintf(locale, sizeof locale, "%sdata\\loc\\locale.big", folder);
    Table table;
    if (!table_load(&table, locale, say)) return 0;
    say("read %u strings from %s", table.rows, locale);
    SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_BELOW_NORMAL);
    Counts counts = { 0 };
    int waited_for_link = 0, done = 0;
    for (int i = 0; i < TRIES && !done; i++) {
        Sleep(WAIT_MS);
        done = patch_memory(&table, waited_for_link < LINK_TRIES, say, &counts);
        /* Count only once the game has had time to load something. */
        if (i >= 5) waited_for_link++;
    }
    if (!done) {
        say("the game never loaded this language's text; nothing changed");
        table_free(&table);
        return 0;
    }
    say("text changed: %u in place, %u moved, %u not changed", counts.in_place, counts.moved, counts.failed);
    /* The game loads its text again at times: keep watching for as long as it
     * runs. A search reads much of the process, so it is done often only just
     * after the changed copy has gone. */
    unsigned since = 0, lost_for = 0;
    for (;;) {
        Sleep(WATCH_MS);
        int lost = !patch_intact(&counts);
        lost_for = lost ? lost_for + 1 : 0;
        unsigned every = !lost ? 20 : lost_for < 40 ? 2 : 8;
        if (++since < every) continue;
        since = 0;
        /* Linked copies only: an unlinked one could not be marked as done. */
        Counts again = { 0 };
        if (!patch_memory(&table, 1, say, &again)) continue;
        counts = again;
        say("the game loaded its text again: %u in place, %u moved, %u not changed", counts.in_place, counts.moved,
            counts.failed);
    }
}

/* The card library is loaded when it is first needed, and may be loaded
 * again later: keep looking for as long as the game runs. */
static DWORD WINAPI keep_points(LPVOID unused) {
    (void)unused;
    int failed = 0;
    for (;;) {
        Sleep(POINTS_MS);
        uint8_t *library = (uint8_t *)GetModuleHandleA(CARDS_DLL);
        if (!library) {
            failed = 0;
            continue;
        }
        if (failed) continue;
        if (points_install(library, say) < 0) failed = 1;
        else points_sync(library);
    }
}

/* Once, and early, before the game has made much of its picture. */
static DWORD WINAPI hook_icon(LPVOID unused) {
    (void)unused;
    if (icon_install(say, NULL)) say("watching for the FIFA Points icon");
    return 0;
}

static DWORD WINAPI serve(LPVOID unused) {
    (void)unused;
    if (net_install(say)) say("lookups of EA's server names are answered with this PC");
    say("starting the server");
    int result = fut13_server_run(game_dir);
    say("the server stopped (%d); see the newest blaze-*.log beside this log", result);
    return 0;
}

/* %APPDATA%\FUT13Enhanced\logs\loader.log, as the server finds its folder
 * (server/blaze/src/paths.rs). A new one each launch. */
static void open_log(void) {
    wchar_t home[MAX_PATH];
    DWORD n = GetEnvironmentVariableW(L"FUT13ENHANCED_HOME", home, MAX_PATH);
    if (!n || n >= MAX_PATH) {
        wchar_t appdata[MAX_PATH];
        n = GetEnvironmentVariableW(L"APPDATA", appdata, MAX_PATH);
        if (!n || n >= MAX_PATH) return;
        _snwprintf_s(home, MAX_PATH, _TRUNCATE, L"%s\\FUT13Enhanced", appdata);
    }
    CreateDirectoryW(home, NULL);
    _snwprintf_s(log_path, MAX_PATH, _TRUNCATE, L"%s\\logs", home);
    CreateDirectoryW(log_path, NULL);
    _snwprintf_s(log_path, MAX_PATH, _TRUNCATE, L"%s\\logs\\loader.log", home);
    DeleteFileW(log_path);
}

static void start(LPTHREAD_START_ROUTINE routine, SIZE_T stack) {
    HANDLE thread = CreateThread(NULL, stack, routine, NULL, stack ? STACK_SIZE_PARAM_IS_A_RESERVATION : 0, NULL);
    if (thread) CloseHandle(thread);
}

static FARPROC windows_export(const char *name) {
    if (!real) {
        char path[MAX_PATH + 16];
        UINT n = GetSystemDirectoryA(path, MAX_PATH);
        if (!n || n >= MAX_PATH) return NULL;
        strcat(path, "\\dinput8.dll");
        real = LoadLibraryA(path);
    }
    return real ? GetProcAddress(real, name) : NULL;
}

HRESULT WINAPI DirectInput8Create(HINSTANCE instance, DWORD version, REFIID iid, LPVOID *out, void *outer) {
    typedef HRESULT(WINAPI * Fn)(HINSTANCE, DWORD, REFIID, LPVOID *, void *);
    Fn fn = (Fn)windows_export("DirectInput8Create");
    return fn ? fn(instance, version, iid, out, outer) : E_FAIL;
}

HRESULT WINAPI DllCanUnloadNow(void) {
    typedef HRESULT(WINAPI * Fn)(void);
    Fn fn = (Fn)windows_export("DllCanUnloadNow");
    return fn ? fn() : S_FALSE;
}

HRESULT WINAPI DllGetClassObject(REFCLSID clsid, REFIID iid, LPVOID *out) {
    typedef HRESULT(WINAPI * Fn)(REFCLSID, REFIID, LPVOID *);
    Fn fn = (Fn)windows_export("DllGetClassObject");
    return fn ? fn(clsid, iid, out) : CLASS_E_CLASSNOTAVAILABLE;
}

HRESULT WINAPI DllRegisterServer(void) {
    typedef HRESULT(WINAPI * Fn)(void);
    Fn fn = (Fn)windows_export("DllRegisterServer");
    return fn ? fn() : E_FAIL;
}

HRESULT WINAPI DllUnregisterServer(void) {
    typedef HRESULT(WINAPI * Fn)(void);
    Fn fn = (Fn)windows_export("DllUnregisterServer");
    return fn ? fn() : E_FAIL;
}

BOOL WINAPI DllMain(HINSTANCE instance, DWORD reason, LPVOID reserved) {
    (void)reserved;
    if (reason != DLL_PROCESS_ATTACH) return TRUE;
    DisableThreadLibraryCalls(instance);
    DWORD n = GetModuleFileNameA(NULL, folder, sizeof folder);
    while (n && folder[n - 1] != '\\') n--;
    folder[n] = 0;
    n = GetModuleFileNameW(NULL, game_dir, MAX_PATH);
    while (n && game_dir[n - 1] != L'\\') n--;
    if (n) game_dir[n - 1] = 0;
    open_log();
    start(serve, 4 << 20);
    start(change_text, 0);
    start(keep_points, 0);
    start(hook_icon, 0);
    return TRUE;
}
