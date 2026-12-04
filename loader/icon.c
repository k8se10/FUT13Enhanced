/* The Ball Points icon (icon.h). */
#define COBJMACROS
#define CINTERFACE
#include <windows.h>
#include <d3d9.h>
#include <string.h>

#include "icon.h"

/* The FIFA Points icon in FIFA 13's store screens (cards0.big): the header
 * bar's, the purchase popup's and the store item's price. */
static const Icon ICONS[] = {
    { 32, 32, D3DFMT_DXT5, 0xa5c3a2667206f59eULL, "header bar" },
    { 128, 128, D3DFMT_DXT5, 0x6bae4914c97571a6ULL, "purchase popup" },
    { 32, 32, D3DFMT_A8R8G8B8, 0x32dbea435124f3afULL, "store price" },
};

/* Marks a texture as already looked at; it goes away with the texture. */
static const GUID CHECKED = { 0x9b5f4a21, 0x13c7, 0x4f0e, { 0x8d, 0x31, 0x46, 0x55, 0x54, 0x31, 0x33, 0x53 } };

typedef HRESULT(WINAPI *SetTextureFn)(IDirect3DDevice9 *, DWORD, IDirect3DBaseTexture9 *);

static SetTextureFn original;
static Icon extra_icon;
static LogFn say;
static int unreadable_logged;

uint64_t icon_hash(const void *bits, size_t pitch, size_t row_len, size_t rows) {
    uint64_t h = 0xcbf29ce484222325ULL;
    for (size_t y = 0; y < rows; y++) {
        const uint8_t *row = (const uint8_t *)bits + y * pitch;
        for (size_t x = 0; x < row_len; x++) h = (h ^ row[x]) * 0x100000001b3ULL;
    }
    return h;
}

/* Where green leads, hand it to blue, keeping a little for an azure. Greys
 * and whites are left as they are. */
static void blue(unsigned *r, unsigned *g, unsigned *b) {
    if (*g <= *r || *g <= *b) return;
    unsigned was = *g;
    *g = *b + (was - *b) * 40 / 100;
    *b = was;
}

static uint16_t tint565(uint16_t c) {
    unsigned r = (c >> 11) * 255 / 31, g = (c >> 5 & 63) * 255 / 63, b = (c & 31) * 255 / 31;
    blue(&r, &g, &b);
    return (uint16_t)(((r * 31 + 127) / 255) << 11 | ((g * 63 + 127) / 255) << 5 | (b * 31 + 127) / 255);
}

void icon_tint(void *bits, size_t pitch, unsigned width, unsigned height, uint32_t format) {
    uint8_t *start = bits;
    if (format == D3DFMT_DXT5) {
        /* Sixteen bytes a 4x4 block; the two colours are at 8 and 10. DXT5
         * always blends four colours, so their order doesn't matter. */
        for (unsigned y = 0; y < (height + 3) / 4; y++) {
            for (unsigned x = 0; x < (width + 3) / 4; x++) {
                uint8_t *block = start + y * pitch + x * 16;
                for (int k = 8; k <= 10; k += 2) {
                    uint16_t c;
                    memcpy(&c, block + k, 2);
                    c = tint565(c);
                    memcpy(block + k, &c, 2);
                }
            }
        }
        return;
    }
    for (unsigned y = 0; y < height; y++) {
        for (unsigned x = 0; x < width; x++) {
            uint8_t *p = start + y * pitch + x * 4; /* blue, green, red, alpha */
            unsigned b = p[0], g = p[1], r = p[2];
            blue(&r, &g, &b);
            p[0] = (uint8_t)b;
            p[1] = (uint8_t)g;
            p[2] = (uint8_t)r;
        }
    }
}

static void look(IDirect3DTexture9 *texture) {
    char seen;
    DWORD size = sizeof seen;
    if (SUCCEEDED(IDirect3DTexture9_GetPrivateData(texture, &CHECKED, &seen, &size))) return;
    seen = 1;
    IDirect3DTexture9_SetPrivateData(texture, &CHECKED, &seen, sizeof seen, 0);
    D3DSURFACE_DESC desc;
    if (FAILED(IDirect3DTexture9_GetLevelDesc(texture, 0, &desc))) return;
    size_t count = sizeof ICONS / sizeof *ICONS;
    const Icon *wanted[sizeof ICONS / sizeof *ICONS + 1];
    size_t n = 0;
    for (size_t i = 0; i <= count; i++) {
        const Icon *icon = i < count ? &ICONS[i] : &extra_icon;
        if (icon->width == desc.Width && icon->height == desc.Height && icon->format == (uint32_t)desc.Format) wanted[n++] = icon;
    }
    if (!n) return;
    int dxt = desc.Format == D3DFMT_DXT5;
    size_t row_len = dxt ? (desc.Width + 3) / 4 * 16 : desc.Width * 4;
    size_t rows = dxt ? (desc.Height + 3) / 4 : desc.Height;
    D3DLOCKED_RECT lock;
    if (FAILED(IDirect3DTexture9_LockRect(texture, 0, &lock, NULL, D3DLOCK_READONLY))) {
        if (!unreadable_logged++) say("a %ux%u texture can't be read (pool %d); the icon may stay green", desc.Width, desc.Height, desc.Pool);
        return;
    }
    uint64_t hash = icon_hash(lock.pBits, (size_t)lock.Pitch, row_len, rows);
    IDirect3DTexture9_UnlockRect(texture, 0);
    for (size_t i = 0; i < n; i++) {
        if (wanted[i]->hash != hash) continue;
        /* Locked for writing so that Direct3D sends it to the card again. */
        if (SUCCEEDED(IDirect3DTexture9_LockRect(texture, 0, &lock, NULL, 0))) {
            icon_tint(lock.pBits, (size_t)lock.Pitch, desc.Width, desc.Height, (uint32_t)desc.Format);
            IDirect3DTexture9_UnlockRect(texture, 0);
            say("Ball Points icon tinted (%s)", wanted[i]->name);
        }
        return;
    }
}

static HRESULT WINAPI set_texture(IDirect3DDevice9 *device, DWORD stage, IDirect3DBaseTexture9 *texture) {
    if (texture) {
        __try {
            if (IDirect3DBaseTexture9_GetType(texture) == D3DRTYPE_TEXTURE) look((IDirect3DTexture9 *)texture);
        } __except (EXCEPTION_EXECUTE_HANDLER) {
            /* Never let the icon take the game down. */
        }
    }
    return original(device, stage, texture);
}

/* Send calls to `target` to `hook`; `original` then calls what was there.
 * Understands the two starts such a function has: Windows' own hot-patchable
 * prologue, and another program's jump already in place. */
static int detour(uint8_t *target, void *hook) {
    static const uint8_t PROLOGUE[5] = { 0x8B, 0xFF, 0x55, 0x8B, 0xEC };
    if (!memcmp(target, PROLOGUE, sizeof PROLOGUE)) {
        uint8_t *trampoline = VirtualAlloc(NULL, 32, MEM_COMMIT | MEM_RESERVE, PAGE_EXECUTE_READWRITE);
        if (!trampoline) return 0;
        memcpy(trampoline, target, 5);
        trampoline[5] = 0xE9;
        int32_t back = (int32_t)((uintptr_t)(target + 5) - (uintptr_t)(trampoline + 10));
        memcpy(trampoline + 6, &back, 4);
        original = (SetTextureFn)trampoline;
    } else if (target[0] == 0xE9) {
        int32_t distance;
        memcpy(&distance, target + 1, 4);
        original = (SetTextureFn)(target + 5 + distance);
    } else {
        say("SetTexture starts with %02X %02X %02X; the icon stays green", target[0], target[1], target[2]);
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

/* Every device runs the same SetTexture: find it through one of our own,
 * made and thrown away. */
int icon_install(LogFn log, const Icon *extra) {
    say = log;
    if (extra) extra_icon = *extra;
    typedef IDirect3D9 *(WINAPI * Create)(UINT);
    HMODULE d3d = LoadLibraryA("d3d9.dll");
    Create create = d3d ? (Create)GetProcAddress(d3d, "Direct3DCreate9") : NULL;
    IDirect3D9 *api = create ? create(D3D_SDK_VERSION) : NULL;
    HWND window = CreateWindowExA(0, "STATIC", "", WS_POPUP, 0, 0, 8, 8, NULL, NULL, NULL, NULL);
    IDirect3DDevice9 *device = NULL;
    if (api && window) {
        D3DPRESENT_PARAMETERS p = { 0 };
        p.Windowed = TRUE;
        p.SwapEffect = D3DSWAPEFFECT_DISCARD;
        p.hDeviceWindow = window;
        IDirect3D9_CreateDevice(api, D3DADAPTER_DEFAULT, D3DDEVTYPE_HAL, window,
                                D3DCREATE_SOFTWARE_VERTEXPROCESSING | D3DCREATE_FPU_PRESERVE | D3DCREATE_NOWINDOWCHANGES,
                                &p, &device);
    }
    int done = 0;
    if (device) {
        done = detour((uint8_t *)device->lpVtbl->SetTexture, (void *)set_texture);
        IDirect3DDevice9_Release(device);
    } else {
        say("could not start Direct3D to find SetTexture; the icon stays green");
    }
    if (api) IDirect3D9_Release(api);
    if (window) DestroyWindow(window);
    return done;
}
