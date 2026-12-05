/* Hooks (hook.h). */
#include <windows.h>
#include <string.h>

#include "hook.h"

int hook_function(uint8_t *target, void *hook, void **original) {
    static const uint8_t PROLOGUE[5] = { 0x8B, 0xFF, 0x55, 0x8B, 0xEC };
    if (!memcmp(target, PROLOGUE, sizeof PROLOGUE)) {
        uint8_t *trampoline = VirtualAlloc(NULL, 32, MEM_COMMIT | MEM_RESERVE, PAGE_EXECUTE_READWRITE);
        if (!trampoline) return 0;
        memcpy(trampoline, target, 5);
        trampoline[5] = 0xE9;
        int32_t back = (int32_t)((uintptr_t)(target + 5) - (uintptr_t)(trampoline + 10));
        memcpy(trampoline + 6, &back, 4);
        *original = trampoline;
    } else if (target[0] == 0xE9) {
        int32_t distance;
        memcpy(&distance, target + 1, 4);
        *original = target + 5 + distance;
    } else {
        return 0;
    }
    DWORD old;
    if (!VirtualProtect(target, 5, PAGE_EXECUTE_READWRITE, &old)) return 0;
    uint8_t jump[5] = { 0xE9 };
    int32_t distance = (int32_t)((uintptr_t)hook - (uintptr_t)(target + 5));
    memcpy(jump + 1, &distance, 4);
    memcpy(target, jump, 5);
    VirtualProtect(target, 5, old, &old);
    FlushInstructionCache(GetCurrentProcess(), target, 5);
    return 1;
}
