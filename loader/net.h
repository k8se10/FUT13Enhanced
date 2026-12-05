/* FIFA 13 finds EA's servers by name. Inside the game those lookups are
 * answered with this PC, where FUT13Enhanced's server runs, so the Windows
 * hosts file is left alone. Memory only. */
#ifndef FUT13ENHANCED_NET_H
#define FUT13ENHANCED_NET_H

#include "text.h"

/* Hook Windows' name lookups. Returns 1 if both are hooked. */
int net_install(LogFn log);

#endif
