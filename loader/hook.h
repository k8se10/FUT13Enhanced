/* Sending a Windows function's calls to one of our own, in memory only. */
#ifndef FUT13ENHANCED_HOOK_H
#define FUT13ENHANCED_HOOK_H

#include <stdint.h>

/* Send calls to `target` to `hook`; `*original` then calls what was there, and
 * is set before the first call can arrive. Understands the two starts such a
 * function has: Windows' own hot-patchable prologue, and another program's
 * jump already in place. Returns 0, changing nothing, for anything else. */
int hook_function(uint8_t *target, void *hook, void **original);

#endif
