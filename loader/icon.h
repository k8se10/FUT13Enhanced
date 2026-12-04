/* The Ball Points icon: the game's FIFA Points icon, tinted blue.
 *
 * The icon sits inside compressed screen files, so it is changed where it is
 * drawn: Direct3D 9's SetTexture is hooked, and the first time a texture of
 * the right size and contents is used its green is turned blue. Memory only;
 * no game file is touched (re_notes/loader.md). Only fingerprints of the
 * game's textures are kept here, never their pixels. */
#ifndef FUT13ENHANCED_ICON_H
#define FUT13ENHANCED_ICON_H

#include <stddef.h>
#include <stdint.h>

#include "text.h"

typedef struct {
    unsigned width, height;
    uint32_t format; /* D3DFORMAT */
    uint64_t hash;   /* icon_hash of the top level */
    const char *name;
} Icon;

/* FNV-1a over `rows` rows of `row_len` bytes, `pitch` apart. */
uint64_t icon_hash(const void *bits, size_t pitch, size_t row_len, size_t rows);

/* Turn the greens of one texture level blue, in place. */
void icon_tint(void *bits, size_t pitch, unsigned width, unsigned height, uint32_t format);

/* Hook SetTexture. `extra` adds one more texture to look for (the test's).
 * Returns 1 if hooked. */
int icon_install(LogFn log, const Icon *extra);

#endif
