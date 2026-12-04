/* Ball Points in the game's store.
 *
 * FIFA 13 takes the "points" balance it shows from Origin. FUT13Enhanced's server
 * keeps Ball Points and sends them as that currency, so the card library
 * already holds the figure: these changes hand it to the store. Memory only;
 * no game file is touched (re_notes/loader.md). */
#ifndef FUT13ENHANCED_POINTS_H
#define FUT13ENHANCED_POINTS_H

#include <stddef.h>
#include <stdint.h>

#include "text.h"

/* Where things are in CardsDLLzf.dll, from its base. */
#define CARDS_DLL "CardsDLLzf.dll"
#define CARDS_GETTER 0x2AFF0        /* the store's balance getter */
#define CARDS_STORE 0x1A97B4        /* pointer to the store object */
#define STORE_BALANCE 0x198         /* its cached balance, 64 bits */
#define CARDS_MANAGER 0x1AEE54      /* pointer to FutDataManager */
#define MANAGER_POINTS 0xC5C        /* the server's points */

/* The getter's first bytes. Anything else there and nothing is changed. */
#define GETTER_BYTES 0x55, 0x8B, 0xEC, 0x83, 0xEC, 0x08, 0x53, 0x56, 0x57, 0x66, 0x0F, 0x57, 0xC0, 0x8B, 0xF9

/* Point the getter at ours. 1: done now. 0: already done. -1: these are not
 * the bytes expected, or the memory can't be written. */
int points_install(uint8_t *library, LogFn log);

/* Keep the store's cached balance, which the purchase check reads, equal to
 * the server's. Does nothing until both objects exist. */
void points_sync(uint8_t *library);

#endif
