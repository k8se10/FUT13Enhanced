/* Ball Points in the game's store (points.h). */
#include <windows.h>
#include <string.h>

#include "points.h"

static const uint8_t ORIGINAL[] = { GETTER_BYTES };

static uint8_t *cards;

/* The server's points as the card library holds them. */
static int server_points(const uint8_t *library, uint64_t *out) {
    __try {
        const uint8_t *manager = *(uint8_t *const *)(library + CARDS_MANAGER);
        if (!manager) return 0;
        int value = *(const int *)(manager + MANAGER_POINTS);
        *out = value > 0 ? (uint64_t)value : 0;
        return 1;
    } __except (EXCEPTION_EXECUTE_HANDLER) {
        return 0;
    }
}

/* Takes the getter's place. It is a member function with no arguments, which
 * __fastcall matches: the object arrives in ecx and nothing is on the stack. */
static uint64_t __fastcall store_balance(uint8_t *store, void *unused) {
    uint64_t value = 0;
    (void)unused;
    if (cards && server_points(cards, &value) && store) *(uint64_t *)(store + STORE_BALANCE) = value;
    return value;
}

int points_install(uint8_t *library, LogFn log) {
    uint8_t *getter = library + CARDS_GETTER;
    uint8_t jump[5] = { 0xE9 };
    int32_t distance = (int32_t)((uintptr_t)store_balance - (uintptr_t)(getter + sizeof jump));
    memcpy(jump + 1, &distance, sizeof distance);
    cards = library;
    __try {
        if (!memcmp(getter, jump, sizeof jump)) return 0;
        if (memcmp(getter, ORIGINAL, sizeof ORIGINAL)) {
            log("the store's balance code at %p is not what was expected; Ball Points are not shown", getter);
            return -1;
        }
        DWORD old;
        if (!VirtualProtect(getter, sizeof jump, PAGE_EXECUTE_READWRITE, &old)) {
            log("cannot write the store's balance code (error %lu)", GetLastError());
            return -1;
        }
        memcpy(getter, jump, sizeof jump);
        VirtualProtect(getter, sizeof jump, old, &old);
        FlushInstructionCache(GetCurrentProcess(), getter, sizeof jump);
    } __except (EXCEPTION_EXECUTE_HANDLER) {
        return -1;
    }
    log("the store now shows Ball Points (card library at %p)", library);
    return 1;
}

void points_sync(uint8_t *library) {
    uint64_t value;
    if (!server_points(library, &value)) return;
    __try {
        uint8_t *store = *(uint8_t **)(library + CARDS_STORE);
        if (store) *(uint64_t *)(store + STORE_BALANCE) = value;
    } __except (EXCEPTION_EXECUTE_HANDLER) {
        /* The library went away between looking and writing. */
    }
}
