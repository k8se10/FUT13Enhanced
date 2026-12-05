# Blaze protocol — FIFA 13 PC

What's confirmed live against `fifa13.exe`, and what's still assumed. Each entry says which.

## Transport
- **Redirector:** `gosredirector.ea.com:42127`, SSLv3, RC4-SHA preferred. **Confirmed 2026-12-03:** the game accepts `blaze-ssl-async` 0.4.0's built-in certificate (the ProtoSSL check is passed).
- **Main server:** wherever the redirector reply points. Our server uses `127.0.0.1:10041`, plain TCP (`SECU=0`). **Confirmed 2026-12-03:** the game accepts the reply and connects in plain TCP.

## Packet header (12 bytes, big-endian u16 fields)
`length, component, command, error, type/flags, id`
- **Type:** `0x0000` request, `0x1000` response, `0x2000` notify, `0x3000` error. Flag `0x0010` means extended length (+u16 high bits). **Confirmed:** `length=179` matched the body of the first request. Response type and the extended-length flag are still assumed.

## TDF body
- **Tags:** 3 bytes = 4 × 6-bit chars (char − 0x20). Confirmed: `8b 39 2b` = `BSDK`.
- **Types:** 0 int (varint: bit7 continue, bit6 sign, 6 bits, then 7-bit groups), 1 string (varint length incl. NUL), 3 struct (0x00 terminated), 6 union (key byte, `0x7F` = unset). Confirmed in the first request: int, string, union-unset. The rest are assumed from Blaze 3.

## Captured requests

### Redirector::getServerInstance (comp 0x0005, cmd 0x0001) — 2026-12-03
```
BSDK "3.19.3.0"  BTIM "Jan 18 2013 18:14:19"  CLNT "FIFA13"  CLTP 0  CPLT 4
CSKU "FIFAPC"  CVER "1217703"  DSDK "8.18.3.0"  ENV "prod"  FPID union(unset)
LOC 1701729619 ("enUS")  NAME "fifa-2013-pc"  PLAT "Windows"  PROF "standardSecure_v3"
```

**Our reply** (**confirmed accepted live**):
`ADDR union(0){ VALU{ HOST "127.0.0.1", IP 2130706433, PORT 10041 } }, SECU 0, XDNS 0`

## Login sequence (captured 2026-12-03, every reply empty)
1. `Util::preAuth` (0x0009/0x0007): `CDAT{IITO 0, LANG enUS, SVCN "fifa-2013-pc", TYPE 0}`, `CINF{...client info..., MAC}`, `FCCR{CFID "BlazeSDK"}`
2. `Util::ping` (0x0009/0x0002), empty body. Repeats every ~15s.
3. `Util::fetchClientConfig` (0x0009/0x0001) ×5, `CFID` = `OSDK_CORE`, `OSDK_CLIENT`, `OSDK_NUCLEUS`, `OSDK_WEBOFFER`, `OSDK_XMS_ABUSE_REPORTING`
4. `Authentication::login` (0x0001/0x0028): `MAIL "" PASS "" TOKN "<base64 Origin token>" TYPE 1`
5. With no persona in the login reply, `Authentication::createPersona` (0x0001/0x0050): `ORIG 0 PASS "" PNAM ""`
6. `Authentication::loginPersona` (0x0001/0x006E): `PNAM ""`
7. Waits ~30s (one ping), then `Authentication::logout` (0x0001/0x0046) and starts over from step 3 → "can't connect".

**Round 4 replies** (assumed Blaze 3 layouts, not yet confirmed): a full preAuth (CIDS, CONF, QOSS, ...), ping `STIM`, an empty fetchClientConfig `CONF` map, login with `PLST` (one persona `FUT13Player`, id 1000001) + `SKEY`/`UID`, a createPersona `PDTL`, loginPersona session info, then the `UserSessions` notifications `UserAdded` (0x02) + `UserSessionExtendedDataUpdate` (0x01).

## UserSessions notification ids (confirmed 2026-12-03)
From the notification-name switch at `0x011EA920` (decrypted image): 1 UserSessionExtendedDataUpdate, 2 UserAdded, 3 UserRemoved, 4 UserSessionDisconnected, 5 UserUpdated, 8 **UserAuthenticated**, 9 UserUnauthenticated.

**Round 6 reply after loginPersona:** UserAuthenticated (8, `UserSessionLoginInfo`) → UserAdded (2) → UserSessionExtendedDataUpdate (1). Field sets come from `tools/re/classmap.txt`.

## Post-login sequence (captured 2026-12-03, round 6 — login completes)
After UserAuthenticated (8), the game sends: `Util::postAuth` → `UserSessions::updateNetworkInfo` → `Util::getTelemetryServer` → `UserSessions::updateHardwareFlags` → `Rooms(0x0015)::selectViewUpdates(UPDT=1)` → `Messaging::fetchMessages` ×3 → `CensusData 0x01` → `AssociationLists 0x06` (OSDK preferred/avoid player lists) → `Clubs 0x0a28` → `fetchClientConfig` ×5 more → **`0x08c9` cmds 1, 2** (FIFA-specific, not yet identified) → `Stats` getKeyScopesMap / getStatGroupList / getPeriodIds → `userSettingsLoadAll` → `userSettingsLoad(FirstTimeFlag)` → `Authentication::hasEntitlement(ONLINE_ACCESS)` → `localizeStrings` → account onboarding (`getEmailOptInSettings`, `getAccount`, `updateAccount`, `userSettingsSave(FirstTimeFlag="0")`) → `userSettingsLoad(AchievementCache)` → **crash**. All of these got empty replies.

**Cause of the crash and the id-text menus:**
- An empty `userSettingsLoad` reply for `FirstTimeFlag` sent the game into EA account onboarding.
- Onboarding needs `localizeStrings` text from the server; with an empty reply, the menus showed raw `SDB_*` ids.
- An empty `userSettingsLoad` reply for `AchievementCache` is the likely crash. A real server returns `UTIL_USS_RECORD_NOT_FOUND` (`0x00C80009`) for unknown keys.

**Round 7 replies:**
- **postAuth:** PSS/TELE/TICK/UROP.
- **getTelemetryServer.**
- **User settings:** load/save/loadAll, persisted to `data/user_settings.txt` (`%APPDATA%\FUT13Enhanced`). A missing key gets `UTIL_USS_RECORD_NOT_FOUND`. `FirstTimeFlag="0"` is seeded.
- **localizeStrings:** our own text, with a readable fallback for unknown ids.
- **Account:** getAccount, updateAccount, getEmailOptInSettings, hasEntitlement.

## Command names
`tools/re/switchnames.py` extracts every id→name switch from the decrypted image into `tools/re/switches.txt`: command, notification and enum names per component. Component `0x0015` = Rooms (`0x0a` selectViewUpdates). Command switches with a sparse range may show a wrong id bias; cross-check against the captured ids.

## OSDKSettings (component 0x08C9, FIFA-specific)
- Registered as `"OSDKSETTINGSInstance"` (0x006C8A40). Commands (switch 0x006A21F0): **1 fetchSettings**, **2 fetchSettingsGroups**.
- **`FetchSettingsResponse`:** `{LSIN list<SettingInteger>, LSST list<SettingString>}`.
- **`FetchSettingsGroupsResponse`:** `{LGRP list<SettingGroup>}`.
- **`SettingGroup`:** `{ID, LSET list<?>, LVWS list<SettingView>}`.
- **`SettingView`:** `{ID, LVDS list<SettingViewData{DEFS HLAB ID TOGG VAL}>}`.
- **`SettingInteger`:** `{DEF HLAB ID LABL LOCF MPVL TOGG}`.
- **`SettingString`:** `{DEF HLAB ID LABL LOCF TOGG}`.
- **Groups the game uses:** `O_SG_LCKR, O_SG_NRAD, O_SG_QMSG, O_SG_SYSS, O_SG_TCKR, O_SG_USER`. Setting ids include `O_GeoOver`, the ticker feeds `O_TF_*` and `O_TK*`, `O_TELEMETRY`, `O_WO_NEWS`, and more (94 `O_*` ids in the image).

## Online Seasons (traced 2026-12-03; requests live, replies untested)

Opening Online Seasons sends: `Clubs::findClubs` (0x000B/0x0514,
`UFLI` = persona), `Clubs::getInvitations` (0x000B/0x0640),
`Stats::getStatGroup` (0x0007/0x0004, `NAME` = "H2HSeasonalPlay") and
`Stats::getStatsByGroupAsync` (0x0007/0x0010, `EID`, `NAME`, `VID`).

- Clubs command numbers come from the name function around `0x011EF790`.
- `getStatsByGroupAsync` gets an empty reply, then notification 0x32
  (`GetStatsAsyncNotification`, name switch `0x01206CA0`) carrying
  `KeyScopedStatValues`: `GRNM`, `KEY` = "No_Scope_Defined", `LAST`,
  `STS{STAT list<EntityStats>}`, `VID`.
- List element types come from the classes' list vtables: `StatDescSummary`
  in the group, `EntityStats` in the values, strings inside `EntityStats`.
- The season parser (`0x010C6610`) checks each stat lookup, so a missing stat
  falls back to a default.
- Season rules are a client config (`CFID` = "FIFA_H2H_SEASONALPLAY", also
  FIWC and Bundesliga). Parser `0x010FC0B0`; defaults when a key is absent:
  `NUM_DIV` 10, `TOP_DIV` 10, `BOT_DIV` 1, `GOLD_DIV` 3, `SILVER_DIV` 6,
  `PTS_WINS` 3, `MAX_GAMES` 10, `NUM_CUPS` 4. Per division, numbered up from
  `BOT_DIV`: `DIV_%d_R`, `DIV_%d_P`, `DIV_%d_T`, `DIV_%d_NAME`. Also read:
  `PTS_TIE`, `PTS_LOSS`, `USR_CR`, `REN_TH`, `LEAGUE_ASSET`,
  `DIVTITLE%d_ASSET`, `CUP_%d_UT/LT/RK/ASSET`.

## Remaining post-login commands (traced 2026-12-03, replies untested)

UserSessions command ids are the name-switch index plus 3 (switch
`0x011EA63A`); Rooms ids are the index plus 10 (`0x0120475C`).

| Command | Reply |
|---|---|
| UserSessions 0x08 updateHardwareFlags, 0x14 updateNetworkInfo, 0x18 overrideUserGeoIPData | empty |
| UserSessions 0x0D lookupUsers (`ULST` = names from the friends list) | `UserDataResponse` {`ULST` list}: empty |
| CensusData 1 subscribe, 2 unsubscribe | empty |
| Rooms 0x0A selectViewUpdates, 0x0B selectCategoryUpdates, 0x96 toggleJoinedRoomNotifications | empty |
| Mail (0x000E) 1 updateMailSettings | empty |
| Messaging 2 fetchMessages | `FetchMessageResponse` {`MCNT` 0} |
| Stats 3 getStatGroupList | `StatGroupList` {`GRPS`} |
| Stats 0x0F getKeyScopesMap | `KeyScopes` {`KSIT`}: empty map |
| GameReporting 2 submitOfflineGameReport | empty |

Still unanswered: **Clubs 0x0A28 getClubsComponentSettings** (the domain ids
the client looks up aren't traced; `findClubs` sends `DMID` 0).

**GameReporting `ResultNotification` is id `0x72`** (name function
`0x011FCD80`), fields `DATA EROR FNL GHID GRID METR VALU`. Not sent: `DATA`
is a variable TDF of unknown type, and no symptom has pointed at it.

**Division counts:** groups `SPDivisionCount`, `SPClubsDivisionCount`,
`SPFIWCDivisionCount`, `SPBundesDivisionCount`; one `EntityStats` per division
(`EID` 1 upwards, `STAT` = [count]). Reader `0x010EDAC0`.

## Season screen downloaders (function `0x01117890`)

Served: the four `*SeasonalPlay` groups and four `*DivisionCount` groups.
Not served (not seen requested; they are logged if they are):
`NormalStatsDownloader`, `FriendlyStatsDownloader`, `FriendStatsDownloader`,
`FIWCSkillPts`, `BundesSkillPts`, `VProPosStats`, `VProStatAccom`.
