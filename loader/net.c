/* Name lookups (net.h). */
#include <winsock2.h>
#include <ws2tcpip.h>
#include <windows.h>
#include <string.h>

#include "hook.h"
#include "net.h"

/* The EA server names in fifa13.exe. */
static const char *const NAMES[] = {
    "gosredirector.ea.com",       "gosredirector.online.ea.com", "gosredirector.scert.ea.com",
    "gosredirector.stest.ea.com", "gosca.ea.com",                "peach.online.ea.com",
};

typedef struct hostent *(WSAAPI *ByNameFn)(const char *);
typedef int(WSAAPI *InfoFn)(const char *, const char *, const ADDRINFOA *, ADDRINFOA **);

static ByNameFn real_by_name;
static InfoFn real_info;
static LogFn say;

static const char *here(const char *name) {
    if (name) {
        for (size_t i = 0; i < sizeof NAMES / sizeof *NAMES; i++) {
            if (_stricmp(name, NAMES[i])) continue;
            say("%s answered with this PC", name);
            return "127.0.0.1";
        }
    }
    return name;
}

static struct hostent *WSAAPI by_name(const char *name) { return real_by_name(here(name)); }

static int WSAAPI info(const char *node, const char *service, const ADDRINFOA *hints, ADDRINFOA **result) {
    return real_info(here(node), service, hints, result);
}

static int hook_export(HMODULE library, const char *name, void *hook, void **original) {
    uint8_t *target = (uint8_t *)GetProcAddress(library, name);
    if (target && hook_function(target, hook, original)) return 1;
    say("could not hook %s; EA's server names are not redirected through it", name);
    return 0;
}

int net_install(LogFn log) {
    say = log;
    HMODULE library = LoadLibraryA("ws2_32.dll");
    if (!library) return 0;
    int hooked = hook_export(library, "gethostbyname", (void *)by_name, (void **)&real_by_name);
    hooked += hook_export(library, "getaddrinfo", (void *)info, (void **)&real_info);
    return hooked == 2;
}
