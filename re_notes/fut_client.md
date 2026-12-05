# FUT 13 client behaviour (CardsDLL and card database)

Static findings, 2026-12-03. Reply shapes are in `fut_web_api.md`; this file
holds what that one can't: values, request bodies, addresses and the game's
own rule tables. Nothing here is confirmed live unless it says so. Addresses
are CardsDLL (base `0x10000000`).

Tools: `tools/re/futapi.py` (reply parsers), `futbody.py` (request bodies),
`futwalk.py <parser>` (nested key switches), `exedis.py`, `crashinfo.py`.

## Request addresses

Base path per call is in `fut_web_api.md`. Resolved full paths under
`ut/game/fifa13/` (suffix builders):

| Call | Path | Seen live |
|---|---|---|
| GetUserInfo / Login | `user` | yes |
| CreateUser | `POST user` | yes |
| GetHistorical | `user/historical` | yes |
| UserCredits | `user/credits` | no |
| User actions | `user/action?actionType=`, `user/action/<NAME>` | yes |
| GetHubData | `hub` | no |
| SquadList | `squad/list` | no |
| LoadActiveSquad | `squad/active?active=true` | no |
| Another user's squad | `squad/active/user/<persona>` | no |
| RetrieveSquad / SaveSquad | `squad/<id>` | no |
| PileSizes | `clientdata/pileSize` | no |
| Tutorial popups | `clientdata/tutorialpopups` | no |
| Manager quest | `clientdata/managerquest` | no |
| UT stats | `utStats` | no |
| Store pack types | `store/purchasegroup` | no |
| Match end | `match/.../end` | no |

Every web call is a class named `Fut...ServerCall` (76 of them); its
constructor stores the call-table index.

## Request bodies

| Call | Builder | Keys |
|---|---|---|
| CreateUser | `0x100CB280` | `useFut1Data`, `clubName`, `clubAbbr`, `purchased` (**live**) |
| Change club name | `0x100CA990` | `clubName`, `clubAbbr` |
| Save squad | `0x100B1110` | `id`, `squadName`, `chemistry`, `starRating`, `rating`, `formation`, `manager[{id}]`, `players[{index, itemData{id}}]`, `captain`, `kicktakers[{index, id}]` |
| Rename squad | `0x100B0A50` | `id`, `squadName` |
| Create match | `0x10030D70` | `squadId`, `type` (`ONLINE`/`OFFLINE`), `tournamentId`, `tournamentTrophyRound`, `seasonId`, `divisionId`, `gameMode` (`TOTW_CHALLENGE`/`GENERIC`), `grantsGameModePrizes`, `customData1` |
| Match end | `0x1004C0A0` | `matchId`, `endReason` (`WIN`/`DRAW`/`LOSS`/`DNF`/`QUIT`/`NO_CONTEST`), `secondsPlayed`, `matchDifficulty`, `myRating`, `opponentRating`, `myMatchStats`, `opponentMatchStats`, `items[]` |
| Match team stats | `0x1004B4A0` | `goals`, `shotsOnTarget`, `successfulTackles`, `corners`, `cleansheets`, `passingPercentage`, `possessionPercentage`, `manOfTheMatch`, `fouls`, `yellowCards`, `redCards`, `offsides` |
| Match item stats | `0x10055360` | `id`, `shots`, `goals`, `yellowCards`, `redCards`, `suspension`, `injuryType`, `injuryGames`, `morale`, `fitness` |
| Move item | `0x100CA0D0` | `itemData[{id, pile, swap, tradeId}]`; `pile` is `club`, `trade` or `purchased` |
| Apply consumable | `0x100C72A0` | `apply[{id}]` |
| Activate item | `0x100D0660` | `itemState` |
| Buy pack | `0x100C0640` | `packId`, `useCredits`, `usePreOrder`, `currency` (`COINS`/`POINTS`/`MTX`) |
| List on market | `0x100C5B60` | `itemData{id}`, `startingBid`, `buyNowPrice`, `duration` |
| Bid | `0x100C8900` | `bid`, `itemData[{id}]` |
| Watch | `0x100C4440` | `auctionInfo[{id}]` |
| Answer offer | `0x100C56E0` | `offerState` (`Accept`/`Reject`) |
| Client data | `0x100C3880`, `0x10155100`, `0x10159530` | `entries[{key, value}]` |
| Club search | `0x100B1A00` | query string: `year=2013`, `type`, `position`, `formation`, `state`, `level`, `nation`, `country`, `league`, `team`, `start`, `count` |

## Values the client accepts

- **`itemType`** (`0x10173600`): `player`, `manager`, `headCoach`, `gkCoach`,
  `physio`, `fitnessCoach`, `kit`, `stadium`, `custom` (badge), `ball`,
  `leaguelogo`. `cardsubtypeid` is worked out by the client when omitted
  (`0x100B3760`).
- **`itemState`:** `invalid` 0, `free` 1, `inGame` 2, `forSale` 5, `offered` 6,
  `activeBadge` 100, `activeHomeKit` 101, `activeAwayKit` 102, `activeBall`
  103, `activeStadium` 104, `active` 255.
- **`injuryType`:** `none`, `head`, `shoulder`, `arm`, `back`, `hip`, `leg`,
  `foot`.
- **`preferredPosition`** (`0x10173258`): GK 0, RWB 2, RB 3, CB 5, LB 7,
  LWB 8, CDM 10, RM 12, CM 14, LM 16, CAM 18, RF 20, CF 21, LF 22, RW 23,
  ST 25, LW 27.
- **`formation`** (`0x10173310`): `f442` 16, `f4231` 3, `f433` 8, and so on;
  the numbers are database formation ids.
- **`resourceId`** (`0x100B3720`): `id & 0xFFFFFF` is the database card;
  bits 24-27 are a version, bits 28-31 flags. With version 0 the client fills
  attributes from its own database; a non-zero version is how special cards
  (TOTW, TOTY) would be sent, with their own `attributeList`.
- **Card JSON nesting:** squad `players` are `{index, itemData{card}}`
  (`0x10058AB0`); `actives` and `manager` are arrays of bare cards;
  `kicktakers` are `{index, id}`.
- **Currencies:** `coins`, `points`. `established` is a Unix time as a string.
- **Hub season numbers** are strings (`0x10157F20` converts them itself).
- **Pile size keys:** the client stores 2, 3 and 4 (`0x10155970`, callback
  `0x100EAAA0`). **2 is the trade pile:** it resizes the same list that the
  `maximumTradePileSize` setting sizes (settings callback `0x100EA8B0`). 4 as
  the watch list is still an assumption, and 3 is unknown.
- **Settings** (`0x100C9030`): only `maximumTradePileSize`,
  `getOperationTimeoutSec`, `clubCreateThreshold`,
  `fifaPointsCancelTransactionFix`.

## Error replies (HTTP status to client error, `0x100B6600`)

Names come from `0x10076B50`.

| Status | Client error |
|---|---|
| 201 | OK |
| 205 | `NO_DATA` |
| 400, 460 | `INVALID_ARGUMENT` |
| 461 | `PERMISSION_DENIED` |
| 465 | `NO_USER_INFO` (**live**: starts club creation) |
| 467 | `PROFANITY` |
| 470 | `NOT_ENOUGH_CREDITS` |
| 475 | `NO_CARD_EXISTS` |
| 476 | `CARD_ESCROWED` |
| 478 | `NO_TRADE_EXISTS` |
| 481 | `ACCOUNT_LOCKED` |
| 483 | `ALREADY_ANSWERED_QUESTION` |
| 485 | `NO_ANSWERING_ATTEMPTS_LEFT` |
| 503 | `SERVICE_UNAVAILABLE` |
| other 4xx/5xx (404 included) | `SYSTEM` |

## Content the module downloads

Under `FUTDYNAMICMESSAGES_URL_BASE` + `/fut/` (`0x10052910`):

| Path | Served now |
|---|---|
| `packs/icebreaker/icebreakerpacklist.json` | yes (**live**) |
| `loc/PC/icebreaker.<lang>.xml`, `loc/PC/leaderboards.<lang>.xml` | yes (**live**) |
| `packs/loc/storepackdescriptions.<lang>.xml` (`0x1015A3F0`, default `en_us`) | no: needed for the store |

Other paths the module builds, whose base URL is not traced: `packs/images/`,
`items/pc/`, `items/images/trophies/pc/` and a numbered `.json` per tournament
trophy (`0x1003A180`).

The card archive's `cards/ini/fcc_<lang>.ini` holds only regional formats.

## Store purchase states

`FutPurchaseItems` knows `PURCHASEERROR` and, through `0x100B38C0`:
`NoTransaction`, `TRANSACTIONCREATED`, `PurchaseStarted`, `PurchaseComplete`,
`PurchaseConsumableCount`, `PurchaseConsume`, `TransactionComplete` and a
cancel state.

## Match end reply (`FutDestroyMatchServerResponse`)

`matchCoins`, `participationAward`, `tournamentCoins`, `seasonCoins`,
`boostConis` (the client's spelling), `boostCountLeft`,
`matchCoinPartials[{type, quantity, value, total}]`,
`matchCoinMultipliers[{type, value}]`, `gameModeAward{coins, bidTokens}`,
`seasonEndResult`, `teamOfTournamentWinner`, `userData`. The server decides
all rewards.

## Screens and the game functions they use

CardsDLL registers 362 functions for its screens (each registration is
`mov [slot], handler` then `mov [slot+4], name`). `tools/re/futscreens.py`
lists which ones each screen package in the player's `cards0.big` refers to.
A name appearing in a screen doesn't prove it is called on opening.

| Screen | Functions referred to |
|---|---|
| `futcreateclub` | CreateUser, GetFUT1TeamName, GetRandomClubName, IsUserIBPackRewarded, RecordTelemetryData, SetShortTeamName, SetTeamName, UpdateCaptainSelection |
| `fcc_login2` | CardsDownloaded, GetCurrentSquadID, GetEmptyCardId, GetIdentityData, GetSquadList, GetSquads, LoadActiveSquad, SaveSquad, ShowPOW, ShowPOWOverlay, StoreCurrentKicktakersOnServer |
| `gamehub` | AddFUTMatchmaking, CardsGetLastUserReliability, DeleteUserRemaining, FutSearch, GetCardIDsForPileDirSort, GetChallengeData, GetEventData, GetFriendsList, GetMyFutTeamId, GetOfflineTournamentInfo, GetOpponentSquadLineup, GetPlayerStatus, GetQuestsList, GetSquads, GetTOTWData, GetTradeSearchResults, GetUserData, GetViewData, GotoSecurityQuestion, HandleEvent, InitializeAdaptor, MyPacksCount, RequestChallengeData, RetrieveHubDynamicData, RetrieveManagerData, SendManagerQuestPowEvents, ServiceCreateSession, SetPlayAFriend, SetPlayAFriendPractice, SkipDeleteUserCountCheck, TerminateAdaptor, WatchListResultsRequest |
| `futhubmenu` | AddFUTMatchmaking, InitializeAdaptor, ServiceCreateSession, SetPlayAFriend, SetPlayAFriendPractice, TerminateAdaptor |
| `futsquads` | AddPlayerToSquad, CancelMatch, CheckTeamEligibility, CreateMatch, GetActiveTournamentId, GetCurrentSquadChemistry, GetCurrentSquadID, GetCurrentSquadManagerId, GetCurrentSquadName, GetCurrentSquadRating, GetCustomTeam, GetCustomTeamManagerID, GetEmptyCardId, GetEventData, GetFifaToFutPositionMapping, GetFormation, GetMyFutTeamId, GetNumCardsWithXOrLessAttribute, GetNumCardsWithXOrLessGamesLeft, GetOfflineActiveTournamentId, GetOfflineTournamentInfo, GetPlayerCardInfo, GetQuestsList, GetSearchResults, GetSpecialCardInfo, GetSquadLineup, GetTeamChemistry, GetTournamentInfo, GetTutorialList, GetUserCardIDs, GetUserData, HandleEvent, IsTeamComplete, IsUserIBPackRewarded, RecordTelemetryData, RetrieveManagerData, SaveSquad, SearchForCollectedCards, SendManagerQuestPowEvents, SetCurrentSquadChemistry, SetFormation, SetNewManager, SwapPlayers |
| `futsquadselect` | CheckIfStringIsProfane, CopySquad, CreateSquadWithName, DeleteSquad, GetCurrentSquadID, GetSquadList, GetSquads, RenameSquad, SelectSquadById |
| `futsquadwizard` | ConstructSquad, GetCategoriesForCollection, GetCurrentSquadID, GetFormation, GetIdentityData, GetLeagueIDsForCategoryInCollection, GetMyFutTeamId, GetUserData, SaveSquad, SetFormation |
| `futclub` | ChangeCardActiveState, GetCardCategory, GetCardInfoForUncollectedLeagueLogoOrBadge, GetCardOptions, GetCategoriesForCollection, GetCustomTeam, GetEventData, GetFaceCardIdForCategoryInCollection, GetLeagueIDsForCategoryInCollection, GetListOfMyClubs, GetManagerCardInfo, GetOfflineSeasonInfo, GetOfflineTournamentInfo, GetPlayerCardInfo, GetQuestsList, GetSearchResults, GetSpecialCardInfo, GetStaffCardInfo, GetStaffGroupsInCollection, GetStatistics, GetStatisticsForNewCardsScreen, HandleEvent, IsCardInSquad, IsCollectionAvailable, IsFutCustomTeam, IsManagerInSquad, LoadActiveSquad, LoadSeasons, RequestStatistics, RequestStatisticsForNewCardsScreen, RetrieveManagerData, SearchForCollectedCards, SendManagerQuestPowEvents |
| `storefront` | ConsumeUserCode, ExitStore, GetCategoryForPackID, GetCategoryIDByEnum, GetCoinsBalance, GetDockData, GetFaceCardIdForCategoryInCollection, IsPackAvailable, LaunchSeasonTicket, PurchasePack, SeasonTicketPurchaseResultCallback, UpdatePackQuantities, UpdateTimeRemaining, ValidateCoinPurchase, ValidatePointsPurchase, ValidateSales |
| `newitemsscreen` | CardsSearchForOwnTrades, GetCardDuplicate, GetCardIDsForPile, GetCardOptions, GetConsumablePileSize, GetCurrentSquadID, GetCurrentSquadManagerId, GetCustomTeam, GetEmptyCardId, GetEventData, GetMaxPileSize, GetPurchasedItems, GetQuestsList, GetSearchResults, GetSpecialCardInfo, GetSquadLineup, GetSquads, GetStatisticsForNewCardsScreen, GetTradePileResults, GetUserCardInfo, HandleEvent, IsCardInSquad, LoadActiveSquad, RecordTelemetryData, RequestStatisticsForNewCardsScreen, RetrieveManagerData, SaveSquad, SearchForCollectedCards, SendAuctionPowEvents, SendManagerQuestPowEvents, SetNewManager |

`futmain` (the shell that holds the others) refers to 103; run the tool for it.

## Rule tables in the card database

Read from the player's install at runtime; don't copy them into the project.

| Table | Holds |
|---|---|
| `fcc_contractcards` (12) | contracts added per player tier (`bronze`, `silver`, `gold`); `cardsubtype` 201 and 202 |
| `fcc_healingcards` (33) | `amount` healed per card |
| `fcc_trainingcards` (94) | attribute boost `amount` |
| `fcc_misccards` (21) | coin cards (`cardsubtype` 231: 100 to 5000), subtypes 232 and 233 with small amounts |
| `fcc_coinrewards` (17) | `coin` and `cap` per `objectiveid`. The module has functions that read it (`0x1011FC30`, `0x1011FCD0`, `0x101251E0`) but nothing references them, so the client appears not to use it |
| `starratingboundaries` (10) | stars by rating: 0.5 up to 56, then 57, 60, 62, 64, 66, 70, 74, 77, 81+ (5 stars) |
| `fcc_chemlinkcalc` (176) | position links per formation |
| `fcc_nationcalc` (211), `fcc_leagues` (35) | nation groups and leagues for chemistry |
| `fcc_bonusvalues`, `fcc_managerbonusvalues` | staff and manager bonuses |
| `createclubnames` (42) | the random club names offered |

No table defines a starter squad: EA's server dealt it.

## Club reply parsers checked (2026-12-03)

- User info `0x1005AA50`, create user `0x100CB3F0` (`starterPack` = bare
  cards), squad list `0x100B2B90`, hub `0x10158C60`, pile sizes `0x10155970`,
  purchased `0x100C28B0`, trade lists `0x1005A780`: key names and nesting match
  `club.rs`.
- Every list handler used there tests for `]` first, so an empty list is safe.
- Squad `0x10058AB0`: at most 5 `actives` (extra ignored), `kicktakers` and
  card stat indexes below 6, `players` indexes below 23.
- Hub `activeMessage.message` is a **string** holding JSON `{message, read}`
  (`0x1015807D`, `0x100CF6C0`), not a list.

## Store (traced 2026-12-03; served, untested live)

- Pack types: `GET store/purchasegroup` → `{timestamp, purchase[]}`, entry
  parser `0x1005B1A0`.
- **Category:** `displayGroup` is one object `{value, priority}`; `value` is
  the category key (the entry's first field, compared by name at
  `0x10030090`). Keys (`0x1002A800`): `points`, `bronze`, `silver`, `gold`,
  `special`, `mypacks`, `seasonticket`.
- `id` is stored in 16 bits; id 20 gets an extra availability check.
  `firstPartyStoreId` is the key used for that check and for quantities.
- `currencies` is an array of `{name, funds, finalFunds}`.
- `state`: `active` = 1, `hidden` and `inactive` = 0. `saleType`: `NONE`,
  `QUANTITY`, `TIME`, `TIME_QUANTITY`.
- Artwork `packs_backgrounds_%d.png` is local, numbers 1-6 (and 99); icons
  1-6.
- Text: `packs/loc/storepackdescriptions.<lang>.xml`, `trans-unit
  resname="..."` with a `source` child (`0x1015AD20`). Names are split at `_`
  and need five parts: `FUT_STORE_PACK_<id>_NAME|DESC`,
  `FUT_STORE_CAT_<key>_NAME|DESC`.
- Buy: `POST purchased` {`packId`, `useCredits`, `usePreOrder`, `currency`} →
  `{purchasedPackId, numberItems, itemList, duplicateItemIdList}`
  (`0x100C0800`).
- Move: `item` {`itemData[{id, pile, ...}]`} → `{itemData[{id, pile, success,
  reason}]}` (`0x100CA420`); piles `club`, `trade`, `purchased`.
- Quick sell: `ut/delete/.../item?itemIds=` → `{totalCredits}` (`0x100C96A0`).

Not traced: the `packType` and `actionType` values, and whether the `item` call
is made with the method the server expects (any non-GET is accepted).

## Special cards are not in the card database (checked 2026-12-03)

`fcc_playercards` has 11,048 rows, one per player (no repeated `carddbid`, all
below 2^24), with `rare` only 0 or 1, and no table holds in-form, TOTY or other
special versions. Specials must therefore be **defined by this project's
server**: a `resourceId` with a non-zero version (bits 24-27), carrying its own
`rating` and `attributeList`. Which `rareflag` values draw which card design is
not traced yet.

Next places to look for the store: the category loader `0x1015AD20`, the
category list builder `0x1002A800` (vtable slot at `0x10161B38`), and the store
screen `storefront.big` (`GetCategoryForPackID`, `GetCategoryIDByEnum`,
`CATEGORY_ID`, `CHILD_CATEGORY`, `IS_MYPACKS_CATEGORY`).

## Club statistics (traced 2026-12-03)

- `GET club/stats/staff` → `{bonus[{type, value}]}` (`0x100C2EB0`). 22 types,
  mapped to bytes by `0x100C2C40` (`contract`, `managerTalk`, `fitness`,
  `physio*` with `physioShoudler` spelt so, `gk*`, `pace`, `shooting`,
  `passing`, `dribbling`, `defending`, `heading`).
- `GET club/stats/club` → `{stat[{contextId, contextValue, type, typeValue}]}`
  (`0x100D1EB0`). `contextId` 1 or 5-8 resets `contextValue` to 0. Type names:
  `0x100D08C0`.
- Other forms of the same call (`0x100D07C0`): `stats/year`,
  `stats/country/%d`, `stats/league/%d`, `stats/newcards`.

## Entry calls with a club (seen live 2026-12-03)

`auth`, `phishing/trusteddevice`, `phishing/question`, `settings`,
`match/reset`, `user`, `userdata`, `store/transaction`,
`clientdata/tutorialpopups`, then not yet seen.

- `userdata`: flat `{onlineELORating, onlineRatedUser, accountResetCount}`
  (`0x100562E0`).
- `store/transaction`: `{state, transactionId, packId, firstPartyStoreId,
  useCount, useTime, useAuth}` (`0x100D2430`). States (`0x100B38C0`):
  `NoTransaction`, `TRANSACTIONCREATED`, `PurchaseStarted`,
  `PurchaseComplete`, `PurchaseConsumableCount`, `PurchaseConsume`;
  `PURCHASEERROR` flags an error.

## Path literals the DLL appends (2026-12-03)

Found by listing every `/`, `?` and `&` literal and the code using it; check
this before serving a call, because the base path alone can be incomplete.

- `purchased/items` (GET list and POST buy), `user/historical`, `user/club`,
  `user/credits`, `user/action?actionType=`
- `squad/active?active=true`, `squad/active/user/<persona>`, `hub`
- `club/stats/staff`, `club/stats/<kind>[/<id>]`
- `club?type=&start=&num=` plus `&cat= &team= &leag= &nat= &lev= &form= &zone=
  &pos= &maxb= &minb= &macr= &micr=`
- `clientdata/tutorialpopups`, `/managerquest`, `/pileSize`, `/totw`
- `store/transaction`
- `/teams?groupId=&count=`, `/friends`, `?group=seasons`,
  `?type=offline|online`, `?divisionId=&seasonId=`, `?offset=&count=`,
  `?tradeId=`, `?tradeIds=`, `/expired`, `?idList=`, `?itemIds=`,
  `?personaList=`, `?personaIdList=`, `/reset`, `/settings`, phishing queries

`clientdata/totw` (`0x10155790`) has the same entry format as the other client
data: the client's own, stored and returned.

## What the store waits for (traced and dumped 2026-12-03)

The store view (vtable `0x10161af8`) update at `0x100306a0` sends
`FUTStoreReady` only when all hold:
1. its filing flag `+0x16c` is 1 (set at the end of `0x10030090`);
2. the store data status (`web manager + 0xf114 + 0x10`) is 1 (set by the
   description file loader, `0x1015a170`);
3. the game's commerce service reports state 5 (`fifa13.exe` interface
   `0xd2fa7fb`, vtable `0x03054c98`, slot `0x9c` → `0x00F1AA90`; the state is
   at `+0x68` of an object with vtable `0x030D5520`). State 7 is entered by
   `DIME-DisconnectedState`.

## Pictures (crash traced 2026-12-03)

- The pack type parser (`0x1005B1A0`) stores both flags **inverted**:
  `displayGroupUseDefaultImage` / `useDefaultImage` false means "download
  `packs/images/packs_backgrounds_<assetId>.png`"; true means use the
  installed art (`data/ui/external/ion_fut/artAssets/packs_backgrounds/`,
  `.big` files in `cards0.big`, numbers 1-6, 99, starter).
- The server sends true. With true, one session (`blaze-1796324930.log`) still
  asked for the three category pictures; why is not traced.
- **A "not found" picture crashes the game.** The image cache
  (`FUTPackImages`, registered at `0x1002C156` with `0x2800`, possibly a size
  limit) falls back to `packs_backgrounds/notfound.png`, which is not in the
  install, and `RnaTextureManipulator::Create` (`fifa13.exe` `0x01C841DB`)
  dereferences the failed 0 x 0 texture on the render thread.
- So the server (`art.rs`) answers every `/content/....png` with a small
  placeholder drawn by this project.

## The store engine (DIME) the FUT store waits on (traced 2026-12-03)

EA's store engine lives in `fifa13.exe`. Its state is at `+0x68` of the object
at `[0x03DD4718]`: 1 load config, 2 scan content, 3 query entitlements,
4 query offers, 5 ready, 6 checkout, 7 disconnected.

- State classes (vtables): LoadConfig `0x30D3F28`, ScanContent `0x30D3FE8`,
  QueryEnt `0x30D3F60`, QueryOffers `0x30D3F8C`, Ready `0x30D3FBC`,
  Disconnected `0x30D3EF8`. Transition table `0x03CEF9BC`: `{count, initial,
  entries}`, entry `{state, n, by-result, n, by-event}`. Events are queued.
- Event 0 (load configuration) leads to LoadConfig from **every** state,
  Disconnected included. Event 2 (disconnected) leaves any query state, ready
  or checkout.
- Disconnected sets its `+0x60` flag on every entry, so that flag says nothing
  about how it got there.
- Query offers (`0x19A3690`) collects the PC offer id of every product in the
  parsed `dimecfg.xml` and enumerates them through the Origin SDK
  (`0x1D60AD0`). Any error from that enumeration posts event 2 (`0x199FC80`).
  With no non-empty ids it makes no call and completes.
- In the stuck game: both queries enabled (`+0x51`, `+0x52`), offers still
  requested (`+0x55` = 1), entitlements done, "online" flag `+0x218` = 1, and
  45 products parsed with 43 PC offer ids (all the real-money FUT packs and
  unlocks).

Loading a config (`0x19A0B20`): it must parse and, once one is loaded, have a
**higher** `fileVersion` (the installed one is 10; equal or lower is ignored).

Where the file comes from (`cfgrouting.xml` in `data7.big`): services
`dimecfg`, `storecfg`, `storedesc` are downloads under the client-config key
`DIME_FILES_PATH`; the `...local` twins read `data/store/` in the install.
The loader (`0x009165E0`) uses the download when online unless
`USE_LOCAL_CFGFILES` is set (default 0). `0x010F2900` also downloads
`<path>dimecfg.xml` or `<path>dimerouting.xml`, and `0x0109B140`
`<path>dime_descriptions_<lang>.xml`.

The server (`dime.rs`) sends `DIME_FILES_PATH` and serves the installed files,
`dimecfg.xml` with the PC offer ids blanked and the version raised by one.
**Not yet tested live.** Not served, format unknown: `dimerouting.xml`,
`dime_descriptions_<lang>.xml`, `dimecfg.xml.bin` (logged 404 if requested).

## FIFA Points (traced 2026-12-03)

- The balance the store shows is **not** the server's `points` currency. It is
  the Origin wallet: the store's getter (`0x1002AFF0`) asks the store engine
  (slot `0xa0`, `fifa13.exe` `0x019A1210`), which calls the Origin SDK
  (`0x01D60780`); the answer arrives as message `0xD14DE00C`. A failed query
  reports 0.
- A pack entry enables buying with FIFA Points if it lists a `points`
  currency, whatever the amount (`0x10051BA8`).
- Superseded 2026-12-04: the server keeps Ball Points and prices packs in them; the loader hands the store the balance (loader.md).

## Calls after opening a pack (seen live 2026-12-03)

- `club/stats/newcards`: the `FutStickerBookStats2ServerResponse` reply, as
  `club/stats/club` (`0x100D07C0` builds both).
- `leaderboards/period/alltime/user/<persona>`: `{category[{id, score{value}}],
  clubInfo{credits, won, draw, loss, trophies, badgeDBid}}` (`0x100C1430`,
  `0x100C0CA0`, `0x100C0C10`).

## Pile key 3 (2026-12-03)

Parser `0x10155970` stores keys 2, 3, 4; callback `0x100EAAA0` keeps them (only
key 2 resizes a list). Live, with 2 and 4 sent and no consumables owned, the new
items screen showed Consumables "FULL!". So 3 is inferred to be the
consumables pile. The screen's `GetMaxPileSize` goes to a service outside the
traced code, so the link is **not** traced directly.

## Pack odds (this project's own, 2026-12-03)

EA never published FUT 13 pack odds. `shop.rs` draws each player with a weight
that falls per rating point: 100 up to 80, then -3 a point to 85, -8 a point to
90, -4 a point above (floor 20). With the install's rare golds, a Premium Gold
Pack holds an 86+ about 1 in 6, 89+ 1 in 43, 91+ 1 in 230, a given 94 1 in 530
(all equal weights: 1 in 4, 21, 82, 163). A first, steeper curve was judged too
hard by the user.

## Special card stats: an outside source (2026-12-03)

`futwiz.com/fifa13/players` (opened once in the user's browser) lists FUT 13
cards with rating, position, club, six stats, and item types for TOTW 1-52,
TOTY, the TOTS sets, MOTM, transfers and upgrades. Its six columns are the
game's `attributeList` indexes 0-5 in order: base Messi reads 93 88 84 96 43 72
in both (its sixth column is headed PHY).

Its `robots.txt` disallows list pages with query strings (`/*/players?*`,
`/*?*page=*`), so the project does not crawl it. Card lists are not committed.

## Special cards: how the client reads them (traced 2026-12-03)

- Card parser (`0x100581D7`...): `rareflag` is stored at card `+0x58`.
- Loader (`0x10056600`): with a non-zero version in `resourceId` (bits 24-27)
  it keeps the server's `rating`, `attributeList` and `teamid`; name and nation
  still come from the database. `rarity` becomes `rareflag & 1`, and the screens
  get `CARD_TOTW = rareflag` (`0x100567ED`, `0x100A93A0`).
- The install's `artassets/cards_bg/cards_bg_<n>` (cards0.big) end in: 01-03
  common bronze/silver/gold, 11-13 rare, 51-53 black (in-form), 60 purple, 61
  blue, 62 blue/red, 63 green, 64 orange, 65 pink, 66 teal, 67-69 blue with a
  bronze/silver/gold corner.
- Type numbers, from the game's own script (`eCardTOTW`, `main/futmain.big` in
  cards_patch.big): `NON_TOTW_CARD` 0, `TOTW_CARD` 3, `PURPLE_CARD` 4,
  `BLUE_CARD` 5, `BLUERED_CARD` 6, `GREEN_CARD` 7, `ORANGE_CARD` 8, `PINK_CARD`
  9, `TEAL_CARD` 10, `TOTY_CARD` 11. Same order as the artwork: 3 → 51-53,
  4..10 → 60..66, 11 → 67-69 (tiered, so it is the Team of the Season design
  despite the name). The server's 3 in-form, 5 TOTY, 6 record breaker, 8 MOTM
  and 11 TOTS match. All those backgrounds are in cards0.big in every size set
  that has specials (plain, 1xx, 3xx, 10xx). **Not yet seen in game.**

The server reads special cards from `%APPDATA%\FUT13Enhanced\data\specials.txt` (the player's,
not in git): `type|player id|rating|position|six numbers`. A rare slot gives
one 1 time in 100.

## Importing a card spreadsheet (2026-12-03)

`tools/import_specials.py <archive.zip>` reads a downloaded FUT 13 spreadsheet
(Name, Rtg, Pos, Card, Nation, six numbers, page link). Ordinary rows match the
install's database exactly by rating and six numbers (10931 of 11135 outfield
rows), which places each special on a player. 32 rows join two cards (name
unlike their own link) and are skipped. Result from the user's file: 1022 of
1070 specials, including exactly the 11 TOTY.

## Squads (2026-12-03)

`POST ut/<game>/squad` creates (body as a save, `players` empty, `id` the
client's choice), `PUT squad/<id>` saves or renames, `GET squad/<id>` loads,
`ut/delete/<game>/squad/<id>` deletes, `squad/list` lists all. Loading a squad
makes it the active one. FUT 13 allows 15. Only creation was seen live
(it got a 404 and the game left Ultimate Team).

## Seasons and tournaments (traced 2026-12-03, served, untested live)

`GET season/list?active=true&count=99` → `{seasons[]}`, entry parser
`0x1006AC40`:
`id`, `divisionId` (stored as `6 - divisionId`, so five divisions),
`type` (`OFFLINE`/`ONLINE`), `numMatches`, `matchLengthMin`, `elgOperation`
(`AND`/`OR`), `elgReq[{eligibilityKey, eligibilitySlot, eligibilityValue}]`,
`matches[{roundId, teamId, difficulty, coins, rewardMult}]`,
`prizeSet[{prizeLevel, thresholdPoint, awardMappings[{awards[{type, value,
count, halId}], timesWon[]}]}]` with `prizeLevel` `RELEGATION`, `MAINTENANCE`,
`PROMOTION`, `CHAMPIONSHIP` and award `type` `coin`, `pack`, `item`;
`trophyResourceId`, `trophyUseCount`, `startDateTime`, `endDateTime`,
`untilStartSeconds`, `untilEndSeconds`, `visStartDays`, `visEndDays`.

`GET tournament/list` → `{tournament[]}`, entry parser `0x100670C0`: `id`,
`type` (`offline`, `online`, `live_offline`, `live_online`), `treeType`
(`knockout`, `group`, `knockout_group`), `aigroup`, `numTeams`, `numRounds`,
`matchlength`, `eligibilityOperation`, `elgReq[]`, `lock` (`UNLOCKED`,
`LOCKED_TROPHIES`, `LOCKED_ATTEMPTS_TEMP`, `LOCKED_ATTEMPTS_PERM`),
`unlockreq`, `awardSet{awards[{awardType, value, halid}]}`, `rounds[{id, coins,
difficulty, rewardMultiplier}]`, `starttime`, `endtime`, `timeUntilStart`,
`timeUntilEnd`, `nextReset`, `triesMax`, `triesPeriod`, `triesRemaining`,
`trophyResourceId`, `trophyUserCount`, `visStart`, `visEnd`.

Also: `season/user?divisionId=&seasonId=` → `{data, divisionId, round,
seasonId}` (`0x100CE7D0`); `tournament/user/<id>` → `{round, tournamentData}`
(`0x100C0000`); tournament opponents → `{teamId[]}` (`0x100B7840`).

Assumed, to confirm from the log: the opponents path
(`tournament/teams?groupId=&count=`), the meaning of `awardType` 1 (coins), the
difficulty scale and the unit of the match length.

## Season list hang (2026-12-03, live)

The prize award mapping parser (`0x1006A1D0`) knows `timesWon` but jumps on
without reading its value. A scalar there is harmless; `[]` desyncs the
tokenizer and the season prize parser (`0x1006A420`) loops for ever. Confirmed
in a dump of the frozen game: one thread at `0x1006A451` → `0x1006AE37` →
`0x1006B4CE`. The key is no longer sent.

Lesson for new replies: a key being in a parser's switch does not mean its
value is read. Check the branch before sending anything nested.

## Competition saves (2026-12-03, live crash)

`data` / `tournamentData` are base64 of `[u32 size][bytes]`, decoded by
`0x1005A050` (compressed when the size exceeds the bytes present). The decoder
reads the size without checking, so `""` crashes the game: it did on
`season/user?type=offline` (crash dump: `0x100CE88B` → `0x10059442`, allocation
of a garbage size). With no save the key is left out. Reports are
`{"round":n,"data":"..."}` (`0x100B69E0`) and
`{"round":n,"tournamentData":"..."}` (`0x100C65E0`). Cup opponents are asked
at `tournament/teams?groupId=%d&count=%d` (`0x100B75BE`), confirmed.

## Transfer market (2026-12-03)

Enums: `tradeState` active/inactive/expired/closed (table `0x10173580`);
`bidState` none/outbid/highest/buyNow (`0x100B3580`); search `type`
any/player/staff/clubInfo/training/development/stadium/ball
(`0x10173490`); `lev` any/gold/silver/bronze; `zone`
goalKeeper/defense/midfield/attacker; `cat` playerGK.. (`0x101733C8`).

Calls: search `GET auctionhouse?type=&start=&num=` plus `micr macr minb maxb
pos zone form lev nat leag team cat` (`0x100C1780`); list
`auctionhouse` body `{itemData{id}, startingBid, buyNowPrice, duration}`
(`0x100C5B60`); bid body `{bid, itemData{id}?}` (`0x100C8900`), reply reads
`credits` and the string `errorState`; watch body `{auctionInfo[{id}]}`
(`0x100C4440`); move body `{itemData[{id, pile: club|purchased|trade,
tradeId?}]}` (`0x100CA0D0`); view `trade?idList=a,b` or `trade/<id>`; remove
`ut/delete/<game>/trade?tradeId=a,b` or `.../trade/expired`. Failures are HTTP
461 / 470 / 478. The exact path and method of the bid and of the deletes have
not been seen on the wire yet, so the server accepts any shape that carries
them.

### Seen live (2026-12-03)

- Selecting a search result asks `GET trade?tradeIds=<id>` (`0x1017668C`,
  `0x100C3B43`). An empty `auctionInfo` crashed the game (null read at
  `CardsDLL+0x7D09D`).
- The hub's `auctionCount` is the Transfer Market tile's live auction number
  (UI property `auctionCount`, `0x100700F0`).

## Match requests (2026-12-03)

Start (`0x10030D60`): `squadId`, `type` ONLINE/OFFLINE, then `tournamentId`
(plus `tournamentTrophyRound` true in a final) or `seasonId` + `divisionId`
(+ `gameMode` GENERIC/TOTW_CHALLENGE, `grantsGameModePrizes`). End
(`0x1004C0A0`): `matchId`, `endReason`, `secondsPlayed`, `matchDifficulty`,
`myRating`, `opponentRating`, `items`, `myMatchStats`, `opponentMatchStats`.
The end report says nothing about the competition, so the server remembers it
from the start. The end reply carries `seasonEndResult`, `seasonCoins` and
`tournamentCoins`. Season and cup quit share the update path; the server takes
HTTP DELETE as the quit (not yet seen live).

Each `items[]` entry is `id` with `goals`, `yellowCards`, `redCards`,
`fitness`, `morale`, `injuryType`, `injuryGames`; zeros are left out (seen in
a live report). On a card, `statsList` and `lifetimeStats` places 0-3 are
games played, goals, yellow cards and red cards (`0x100A7150`).

### After Buy Now (2026-12-04)

The search screen's script treats a card bought outright as unassigned
(`FUT_UNASSIGNED_CARDS_CRITICAL_SECTION`) and the game goes to New Items,
asking for `purchased/items`. So the server puts it in that pile itself; the
game sends no move for it.

### Loading a competition save: no empty case (2026-12-03, crash dumps)

- The loader (`0x100647D0`: 3 bytes, u32 count of 24-byte records, u32 count
  of 128-byte records, then it replays to `round`) never fails and never
  checks its pointer.
- Season handlers (`0x1008B780`, `0x10087E30`) skip it when `seasonId` is -1.
  With the online flag and -1, `0x1008B780` looks for an ONLINE season of the
  club's division and reports FAIL if there is none.
- The cup handler (`0x10078600`) loads whatever it got: a cup with no save
  must be refused (HTTP error).
- The parser stores `round` minus one (season only).
- `tournament/user/list` is GetActiveTournaments (`{"tournamentId":[...]}`).

## Duplicates (2026-12-04)

`duplicateItemIdList` entries are `{itemId, duplicateItemId}` (parsers
`0x100C0800`, `0x100C28B0`): the new item and the copy already owned. A card
with a non-zero duplicate id gets `HAS_DUPLICATE` (`0x1009DBA9`). The server
refuses to move a duplicate to the club unless the move carries `swap`
(request `0x100CA0D0`). Not yet seen live.

## Moving a bought card (seen live 2026-12-04)

After `POST trade/<id>/offer` wins, the game sends `PUT item` with
`{id: <tradeId>, pile: "purchased"}`, and goes on naming the card by the
trade id. The reply must echo the requested `pile`: a refusal marked `trade`
with "Destination Full" is shown as a full trade list.

## Team of the Week challenge (traced 2026-12-04, not yet seen live)

The screens (`futtotwsquad`, `futtotwchallenges`) have no calls of their own
beyond `clientdata/totw` (the client's record of what it completed). They take
the newest *public* club among the friends' clubs:

1. `clubUser?personaList=<friend names>`: `user[{persona, personaId, public}]`
   (parser `0x100BF9F0`).
2. `user/list?personaIdList=<ids>`: `user[{personaId, clubName, clubAbbr,
   established, badge{resourceId}, homekit{resourceId}, awaykit{resourceId},
   squadList{squad[{id, squadName, formation, chemistry, rating}]}}]` (parser
   `0x100C7D90`; the squad entries use the squad-list parser `0x10057D50`).
3. `squad/<id>/user/<personaId>`: an ordinary squad load reply.

The challenge screen sorts the club's squads into tabs by name (`0x10096070`):
containing `TOTW`, containing `TOTY`, anything else (`SPECIAL`). The card's
week number is the card object's field `+0x10C` (`CARD_TOTW`); where that is
filled from is not traced. A match from here starts with `gameMode`
`TOTW_CHALLENGE` and `grantsGameModePrizes`; the prize goes back in the end
reply's `gameModeAward.coins`. The values of `matchDifficulty` are not seen.

Two rules come from the screens' own scripts (2026-12-04):

- `futtotwsquad` (the preview) shows the squad with the **highest id**
  (`GetTOTWSquadId`), so the week's squad must outrank the others. The squad
  name is the week text on screen.
- `futtotwchallenges` takes each tab's squads, asks for lineups by **exact
  name** (`RequestSquadsLineup`, DLL `0x10096B50`) and looks up a challenge's
  result by name, so a name must not change while the squad is the same.

The screen scripts are Apt movies (EA's ActionScript 2) inside each screen
package; a linear listing is enough to follow them.

Squad places in each formation are in the order of the game database's
`formations` table (`data0.big`, `data/db/fifa_ng_db.db`): keeper, defence
from the right, midfield, attack. Checked against a saved 4-3-2-1 squad.

## Consumables (2026-12-04, not yet seen live)

- The game lists owned ones with `GET club?type=development&level=any`, with no
  `count`. Their `itemType` is `contract`, `health`, `training` or `misc`; the
  client looks the subtype up in its own database from `resourceId`.
- `cardsubtype`: 201 player contract (`bronze`/`silver`/`gold` columns are the
  contracts added by the player's tier), 202 manager contract, 211-217 one
  injury (211 head ... 215 knee, 216 leg, 217 foot; no 214 card), 218 any
  injury, 219 fitness, 220 squad fitness, 221 team talk, 222 squad team talk.
  Descriptions are built at `0x101233D0`. The injury names a card shows and the
  `injuryType` values are matched by order (`knee` card, `hip` type); that
  pairing is inferred.
- Apply: `item/<id>` with `apply[{id}]` (`0x100C7000`, `0x100C72A0`), reply
  `itemData[<item>]` (`0x100C7400`). ActivateCard shares the path and sends a
  different body (`0x100D0660`). Not known: the HTTP method, and whether `<id>`
  is the card's item id or its database id (the server takes either).
- Not known: whether the match report's `fitness` and `morale` are new values
  or changes. The server takes 1-99 as new values.
- Not yet served: training, position and formation cards, staff cards, and
  consumables in the trade pile or market.

**Update (2026-12-04):** the server now gives a consumables pile size of 50 (the
figure a contemporary FIFA 13 guide states), not 60.

## Viewing cards (seen live 2026-12-04)

`GET item?idList=a,b` (ViewCards, reply parser `0x100C6DA0`,
`{itemData[<item>]}`), asked for a new duplicate and the copy owned.

## Squad replies list all 23 places (found live, 2026-12-04)

- `POST squad` sends an empty squad (`players: []`). The server answered the
  following `GET squad/<id>` with no places, and 48 ms later the game saved the
  previous squad's 23 players into it.
- Parser `0x10058AB0`: each listed player is written to `squad->players[index]`
  (index under 23). A place with no `itemData` writes a null card, which
  empties it. Places not listed keep what the object already holds.

- The same omission kept the introduction squad's card at place 22 (an id the
  club never had). Every squad save carried it and the server refused them all
  (93 in one session). Such places are now left empty and the rest saved.
- Quick sells arrive as `GET ut/delete/<game>/item/<id>` or
  `?itemIds=a,b,...`.

## Trade pile card states (2026-12-05)

The Transfer List screen (`tradepile`, `handleA` and `ShowListItem`) acts on a
card only when its state is NONE or EXPIRED. `tradeState` maps `active`,
`inactive`, `expired`, `closed` to 1-4 (table at CardsDLL `0x10173580`); 2 is
CANCELLED to the scripts and an unknown word gives -1, and both ignore the
button silently. A card never listed is sent with no `tradeState` at all.

## Training, position and formation cards (2026-12-05, static)

- `fcc_trainingcards`: 94 rows, ids 5003001-5003094. The `cardsubtype`s:
  51-57 player training (pace, shooting, passing, defending, heading,
  dribbling, all), 61-67 goalkeeper training (diving, handling, kicking,
  reflexes, positioning, speed, all), 71-86 player formation, 91-110 position,
  121-136 manager formation. `itemType` is `training`.
- Formation ids, in `cardsubtype` order for both families: 23, 24, 25, 27, 14,
  3, 13, 6, 7, 8, 19, 16, 21, 29, 30, 31 (names, table `0x10173310`).
- Position cards, from>to by position id, 91-110: 8>7, 7>8, 2>3, 3>2, 16>27,
  12>23, 27>16, 23>12, 27>22, 23>20, 22>27, 20>23, 14>18, 18>14, 10>14, 14>10,
  18>21, 21>18, 21>25, 25>21.
- A player's `training` is the training card's `carddbid` (parser `0x10057EC0`,
  card+0x54); the client works out the boost itself (`0x100A6780`). Position
  and formation are the card's own `preferredPosition` and `formation`.
- That training lasts one match is from how FUT worked, not from the code.

## Staff bonuses (2026-12-05, static)

`club/stats/staff` values are per cents; the apply screen shows a card's amount
plus that share. `headcoachcards.attribute` 0-5 and `gkcoachcards.attribute`
0-5 are the training stats in the order above; `physiocards.attribute` 0-6 the
injuries; `fitnesscoachcards.amount` the fitness bonus; `managercards` has
`negotiation` and `talkrating`, 0-3.

## Making a club item active (2026-12-05, static)

`item/<id>` with `{"itemState":"active"}` (builder `0x100D0660`); the reply
parser (`0x100D04C0`) reads no keys. Whether `<id>` is the item's or the card's
is not confirmed: either is accepted. The screen then reloads the active squad.

## Leaderboards, trophies (2026-12-05, static; not served)

- `leaderboards/options` (parser `0x100CCA40`): `options` (list of
  `{id, category|period|view: [{id, display, description, image, default}]}`),
  `permutations` (list of `{url, category, period, view}`), `selection`
  (`{category, period, view}`), `scrollDelay`. Entry names come from
  `LOC_LB_<id>` strings.
- A trophy's `items/pc/<id>.json` (parser `0x100380D0`): `tournamentId`,
  `tournamentType`, `assetName`, `silName`, `locString`. The pictures it names
  are in EA's format, which this project has none of.

