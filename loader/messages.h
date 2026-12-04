/* FUT13Enhanced's own wording. Every string here is ours: the game's text is never
 * copied into the project, only changed where it is already loaded. */
#ifndef FUT13ENHANCED_MESSAGES_H
#define FUT13ENHANCED_MESSAGES_H

#define UNREACHABLE "Couldn't reach the OfficialK8 servers. Check that the FUT13Enhanced server is running, then try again."
#define NOT_YET "That isn't available yet. FUT13Enhanced is single player for now."
/* Ball Points: the server's amounts (server/blaze/src/club.rs). */
#define NO_POINTS_SALE "Ball Points are free and can't be bought. You get 500 every day and 50 for every match you win."
#define ABOUT_POINTS "About Ball Points"
/* Shown once, on the first visit to the hub. The server raises it as an
 * unfinished match, which it never otherwise reports. */
#define POINTS_INTRO                                                                      \
    "WELCOME TO BALL POINTS\r\n\r\n"                                                      \
    "A new club starts with 5,000 BP. You get 500 more every day and 50 for every match " \
    "you win.\r\nBuy packs with Ball Points or coins. Ball Points are free and never sold."

/* Whole messages, by the game's key. */
static const struct { const char *key, *text; } MESSAGES[] = {
    { "ENTER_FUT_POPUP_PROBLEM", UNREACHABLE },
    { "ENTER_FUT_POPUP_TRY_AGAIN_LATER", UNREACHABLE },
    { "OSDK_BLAZE_SERVER_ERROR", UNREACHABLE },
    { "OSDK_A_R349", UNREACHABLE },
    { "OSDK_LOST_CON", "Lost the connection to the OfficialK8 servers. Check that the FUT13Enhanced server is running." },
    { "FUT_EASERVER_OPERATION_FAIL", NOT_YET },
    { "CARDS_CB_ERR_DATABASE_ERROR", NOT_YET },
    { "Pack_NotEnoughPoints", "You don't have enough Ball Points for this pack.\r\nDo you want to know how to get more?" },
    { "FUT_FUT_MONEY_NOT_AVAILABLE", NO_POINTS_SALE },
    { "FUT_ADD_FUT_MONEY", ABOUT_POINTS },
    { "FUT_PURCHASE_FUT_MONEY", ABOUT_POINTS },
    { "FUT_CLICKTOADD_FUTMONEY", ABOUT_POINTS },
    { "FUT_CHALKTUT_EASST_FIFAPOINTS", "Ball Points arrive every day, free." },
    { "FUT_CHALKTUT_FIFA_POINTS_FOOTER", "Free every day, and for every match you win." },
    { "FUT_CHALKTUT_FIFAPOINTS_FASTESTWAY", "Free every day, and for every match you win." },
    { "FUT_CHALKTUT_FIFAPOINTS_STOCKUP", "You get Ball Points every day, so check back for new packs." },
    { "FUT_CHALKTUT_FIFA_POINTS_STOCKUP", "You get Ball Points every day, so check back for new packs." },
    { "FUT_STORE_CAT_POINTS_DESC", NO_POINTS_SALE },
    { "STORE_WELCOME", "Welcome to the FIFA 13 Store!" },
    { "FUT_GH_FIFAPOINTS_0", "^H^BALL" },
    { "FUT_LeftPreviousMatch", POINTS_INTRO },
};

/* Names replaced wherever they appear, longest first. */
static const struct { const char *from, *to; } NAMES[] = {
    { "FIFA Points", "Ball Points" },
    { "FIFA points", "Ball Points" },
    { "FIFA POINTS", "BALL POINTS" },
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
