/* FUT13SP's own wording. Every string here is ours: the game's text is never
 * copied into the project, only changed where it is already loaded. */
#ifndef FUT13SP_MESSAGES_H
#define FUT13SP_MESSAGES_H

#define UNREACHABLE "Couldn't reach the OfficialK8 servers. Check that the FUT13SP server is running, then try again."
#define NOT_YET "That isn't available yet. FUT13SP is single player for now."

/* Whole messages, by the game's key. */
static const struct { const char *key, *text; } MESSAGES[] = {
    { "ENTER_FUT_POPUP_PROBLEM", UNREACHABLE },
    { "ENTER_FUT_POPUP_TRY_AGAIN_LATER", UNREACHABLE },
    { "OSDK_BLAZE_SERVER_ERROR", UNREACHABLE },
    { "OSDK_A_R349", UNREACHABLE },
    { "OSDK_LOST_CON", "Lost the connection to the OfficialK8 servers. Check that the FUT13SP server is running." },
    { "FUT_EASERVER_OPERATION_FAIL", NOT_YET },
    { "CARDS_CB_ERR_DATABASE_ERROR", NOT_YET },
};

/* Names replaced wherever they appear, longest first. */
static const struct { const char *from, *to; } NAMES[] = {
    { "FIFA Ultimate Team EA Servers", "OfficialK8 servers" },
    { "EA SPORTS Football Club servers", "OfficialK8 servers" },
    { "EA SPORTS servers", "OfficialK8 servers" },
    { "EA SPORTS Servers", "OfficialK8 servers" },
    { "EA Sports servers", "OfficialK8 servers" },
    { "EA Sports Servers", "OfficialK8 servers" },
    { "EA SPORTS server", "OfficialK8 server" },
    { "EA Sports server", "OfficialK8 server" },
    { "EA SERVERS", "OFFICIALK8 SERVERS" },
    { "EA Servers", "OfficialK8 servers" },
    { "EA servers", "OfficialK8 servers" },
    { "EA SERVER", "OFFICIALK8 SERVER" },
    { "EA Server", "OfficialK8 server" },
    { "EA server", "OfficialK8 server" },
};

#endif
