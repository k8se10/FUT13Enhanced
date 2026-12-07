# Known Issues

| # | Title | Status |
|---|---|---|
| 1 | FUT mode cannot connect: EA servers are offline | Partially Resolved |
| 2 | Crash after login + menus show raw SDB_* string ids | Resolved |
| 3 | Online features report "unavailable" (FUT, EAS, MOTD) | Investigating |
| 4 | FIFA 09 Ultimate Team revival | Roadmap Idea |
| 5 | FUT club data: coins, stats, FIFA Points, card catalogue | Open |
| 6 | Online Seasons times out from the main menu | Investigating |
| 7 | Online notice and "OfficialK8 servers" naming | Roadmap Idea |
| 8 | Match types show errors in Ultimate Team | Open |
| 9 | Replace FIFA Points with a daily currency | Partially Resolved |
| 10 | AI Players that make the transfer market live | Roadmap Idea |
| 11 | Ship FUT13Enhanced as a drag-and-drop DLL | Partially Resolved |
| 12 | Input stops on the main menu after deleting the club | Open |
| 13 | A scroll sound repeats on pause and during a match | Open |
| 14 | FUCM: FIFA Ultimate Career Mode | Roadmap Idea |

---

## Issue #1 — FUT mode cannot connect: EA servers are offline
**Status:** Partially Resolved: login now completes (round 7). Post-login issues are tracked in issue #2.

**Scope (user, 2026-12-03):** every symptom so far shows up in **both** online entry points: the connection at the start screen *and* the connection on entering Ultimate Team. These include "can't connect", the SDB_* id text and the crashes. Treat each fix as covering both flows, and check both when testing.

EA shut down FIFA 13's online services. FUT needs the Blaze redirector, a Blaze server and the FUT web backend.

### 2026-12-03 — Round 1
- Endpoints found by static string scan (see `CLAUDE.md` §1).
- Hosts redirect + `server/listener.py` set up to capture the game's first traffic. Waiting on the first live capture: SSL vs plain, and the first Blaze packet.

### 2026-12-03 — Round 2: first live capture
- Game connects to `127.0.0.1:42127` and sends an **SSLv3** ClientHello (record version `03 00`). Offered cipher suites: `0005` RC4-SHA, `0004` RC4-MD5, `002f` AES128-SHA, `0035` AES256-SHA. No compression.
- With no reply it waits about 20s, reconnects once, then shows "can't connect to EA server". Nothing arrived on 44125/80/443, so the redirector is the first gate.
- `fifa13.exe` embeds "OTG3 Certificate Authority" and "GOS 2011 Certificate Authority", the same as other DirtySDK ProtoSSL titles. Built `tools/ssl_probe` with `blaze-ssl-async`'s certificate to test whether FIFA 13's ProtoSSL accepts it. **Waiting on a live test.**
- **Result (same day): certificate accepted.** Handshake OK, and the decrypted first request is `Redirector::getServerInstance` (comp 0x0005, cmd 0x0001), BlazeSDK 3.19.3.0, client FIFA13, `fifa-2013-pc`. Details in `re_notes/blaze_protocol.md`.
- If the certificate had been rejected, the fallbacks are (a) a loader-DLL hook that skips ProtoSSL's certificate check (phase 2 moved earlier), or (b) an on-disk patch of the check, which needs explicit approval and a backup.

### 2026-12-03 — Round 3: redirector reply + main server
- `server/blaze` answers getServerInstance with `127.0.0.1:10041` over plain TCP. The main server logs every request and sends an empty reply to unknown ones. **Waiting on a live test** to see whether the game connects to 10041, and what it asks for next.

### 2026-12-03 — Round 4: login sequence mapped
- Redirector reply confirmed. The game connects to 10041 and runs preAuth → ping → fetchClientConfig ×5 → login (Origin token) → createPersona("") → loginPersona(""), then logs out after ~30s. Full sequence in `re_notes/blaze_protocol.md`.
- Real replies now exist for every step, plus the UserSessions notifications sent after loginPersona (the likeliest thing the 30s wait is for). **Waiting on a live test.**

### 2026-12-03 — Round 5: login still stalls; static analysis of fifa13.exe
- Live result: login reply accepted (no more blank-name createPersona). loginPersona is sent with our persona, then the same ~30s stall → logout. No `postAuth` is ever sent, so the client never considers login complete.
- Static analysis of the TDF member tables (`re_notes/tdf_member_tables.md`): our login and session reply layouts match the game's classes. FIFA 13's SDK has a **`UserAuthenticated`** notification (payload `UserSessionLoginInfo`) that we don't send, which is the leading suspect.
- `.text` is encrypted on disk, so notification ids and the login state machine aren't readable statically. Set up `tools/re/dump_on_stall.py` (full-memory minidump about 5s after loginPersona, no debugger) and `tools/udp_listener.py` (UDP 17502, to see whether QoS probes are involved). **Waiting on a live test.**

### 2026-12-03 — Round 6: memory-dump analysis
- A stall-time dump (787 MB) showed `.text` decrypted in memory. UDP 17502 got no traffic, so QoS isn't the stall.
- Confirmed UserSessions notification ids from the game's own code. **UserAuthenticated = 8**, and we never sent it.
- `tools/re/classmap.py` maps all 871 TDF class names to their exact fields, so reply layouts no longer rely on other games' shapes.
- Server now sends UserAuthenticated (exact `UserSessionLoginInfo` fields) before UserAdded and ExtendedDataUpdate. PersonaDetails fixed (no XTYP). **Waiting on a live test.** The dump watcher is re-armed in case it still stalls.

### 2026-12-03 — Round 7: login completes
- **Confirmed live:** with UserAuthenticated (8), the game finishes login, sends `postAuth`, and runs about 35 post-login requests. Issue #1's login stall is fixed. What follows is issue #2.

---

## Issue #2 — Crash after login + menus show raw SDB_* string ids
**Status:** Resolved: no crash since round 9 (confirmed live 2026-12-03). The game reaches the menus and stays connected. The remaining service errors are tracked in issue #3.

**Scope (user, 2026-12-03):** reproduces from **both** the start-screen connection and the Ultimate Team connection. Both run the same login → postAuth → OSDK fetch sequence (settings, configs, stats), so the crash is in the shared online-session setup, not in FUT-specific code. The crash sites support this: `0x0110D683` and `0x0069EBA0` are both OSDK settings code.

Every post-login request got an empty reply. An empty `FirstTimeFlag` setting started EA account onboarding, whose menu text comes from `localizeStrings`; that reply was empty too, so raw ids showed. The game crashed about 0.2s after `userSettingsLoad(AchievementCache)`. No Windows crash dump was found. Full sequence in `re_notes/blaze_protocol.md`.

### 2026-12-03 — Round 1
- Implemented postAuth, getTelemetryServer, persistent user settings (missing key → `UTIL_USS_RECORD_NOT_FOUND` 0x00C80009, from the game's error-name function), localizeStrings (own text + readable fallback), getAccount/updateAccount/getEmailOptInSettings/hasEntitlement. Seeded `FirstTimeFlag="0"` so onboarding is skipped. **Waiting on a live test.**

### 2026-12-03 — Round 2
- **Live:** `FirstTimeFlag` now loads (no onboarding, no id-text menus), and `AchievementCache` gets `UTIL_USS_RECORD_NOT_FOUND`. The game **still crashes** about 0.16s later. So that reply was not the cause; the crash follows it in time only.
- Enabled Windows Error Reporting LocalDumps for `fifa13.exe` (`tools/wer_localdumps.ps1`, full dumps to `dumps/crash/`) to get the faulting address. Suspects: the empty Stats replies (getKeyScopesMap / getStatGroupList / getPeriodIds) and the unidentified FIFA component `0x08c9`. **Waiting on a crash dump.**

### 2026-12-03 — Round 3: root cause from the game's own crash dumps
- The game writes its own dumps to `D:\FIFA 13\Game\FIFACrashDump_CL1217703_<date>.dmp`, which is why WER LocalDumps produced nothing.
- **All three crashes (16:04:18, 16:09:13, 16:10:11) are identical.**
  - Each one matches a server disconnect in the log of the same run (16:04:19 / 16:09:13 / 16:10:11).
  - Each is `C0000005` reading address 0 at `0x0110D683`, with `eax=0`, the same registers, and the same 10-frame call stack.
  - In each run, the empty replies were: OSDKSettings `0x08c9` cmds 1 and 2, Stats getKeyScopesMap / getStatGroupList / getPeriodIds.
- **Crash site (function `0x0110D4F0`):** it gets subsystem `'stgm'` and looks up the group with key `[0x3C960C8]` = `"O_SG_TCKR"` (vtable +0x14). The lookup returns null, and `->vtbl[0x20]("O_GeoOver")` then dereferences it with no null check.
- **Component `0x08c9` = OSDKSettings** (registered as `"OSDKSETTINGSInstance"` at `0x006C8A40`). Its classes: `FetchSettingsResponse{LSIN list<SettingInteger>, LSST list<SettingString>}`, `FetchSettingsGroupsResponse{LGRP list<SettingGroup>}`, `SettingGroup{ID LSET LVWS}`. The game knows six groups: `O_SG_LCKR, O_SG_NRAD, O_SG_QMSG, O_SG_SYSS, O_SG_TCKR, O_SG_USER`.
- **Root cause:** the empty OSDKSettings replies leave the settings groups empty, so the `O_SG_TCKR` lookup returns null and the game crashes. The round-2 user-settings change was unrelated (crash is unchanged across runs).
- **Fix:** `OSDKSettings::fetchSettingsGroups` (cmd 2) now returns the six `O_SG_*` groups, with `ID` only. `LSET`'s element type is unconfirmed, and the crash site null-checks individual settings (`test eax,eax` after `vtbl+0x20`), just not the group. `fetchSettings` (cmd 1) is still empty. The command names come from the switch at `0x006A21F0`. **Waiting on a live test.**

### 2026-12-03 — Round 4: second crash, one level deeper
- **Live:** the `O_SG_TCKR` crash is gone (the game no longer reaches 0x0110D683). New crash, `FIFACrashDump_..._16.14.26.dmp`: `C0000005` reading address 0 at **`0x0069EBA0`** (function `0x0069E9C0`). It gets group `O_SG_USER`, then `group->vtbl[0x38]("UACCT")` (the view lookup) returns null and is dereferenced, then `->vtbl[0x1C]("O_SPAMEA")`. The groups carried no views.
- `tools/re/settingsmap.py` mapped the ids each function uses together. Setting-id globals `0x3C96048–0x3C960E0` hold groups `O_SG_USER/TCKR/QMSG`, views `MUPSET INV UGEN UACCT ULCKR`, and data ids `O_SPAMEA O_SPAMPART O_FWD_EMAIL O_EGstat O_MYT O_OPT O_V_ROOM O_JS O_HM O_PR O_SS O_SD O_CP O_NT O_GEO O_RK O_MIN O_MAX O_DSR O_DNF O_GM O_LN O_HV O_PM O_MYPT O_OPPT`.
- **Rule adopted (user direction):** null/empty is never a safe reply value. This client dereferences lookups without checks, so replies must be fully populated. Recorded in `CLAUDE.md` §6.
- **Fix:** `server/blaze/src/settings.rs`. Every group has every view, and every view has every data id. Values: "No" for opt-ins, "OSDK_ANY" for matchup filters, "0" for flags. Also populated `AssociationLists::getLists` (friends + OSDK preferred/avoid lists, by identity) and `Stats::getPeriodIds` (real day/week/month period numbers). **Waiting on a live test.**
- **Still empty, and why:** `fetchSettings` (int vs string type per id unconfirmed; a wrong type is worse than missing), `getStatGroupList` / `getKeyScopesMap` (group and scope names the game expects aren't known yet), `fetchMessages`, `CensusData`, `Clubs 0x0a28`, `Rooms selectViewUpdates`, `fetchClientConfig` maps.

### 2026-12-03 — Round 5: auditing replies before the next launch (user direction: check first, don't wait for crashes)
- **Config maps (`Util::fetchClientConfig`, 10 ids `OSDK_CORE/CLIENT/NUCLEUS/WEBOFFER/TICKER/ABUSE_REPORTING/ARENA/ROSTER/SPONSORED_EVENT/XMS_ABUSE_REPORTING`):** reads go through `cfg->vtbl[4](key, default)` (e.g. `OSDK_PRESENCE_POLL` 10000 at `0x00694B39`, `OSDK_CLUBS_MAX_SEARCH_RESULT` 50 at `0x00723516`). They return a value, not a pointer, so **an empty config map cannot null-crash.** It only changes behaviour where the live value differs from the default.
- `tools/re/configdefaults.py` lists every `push default; push "KEY"; call reg` site, 1931 in all. **This over-matches.** The same call shape is used by localization (`NEWS_UP`) and UI flow variables: `ENTER_FUT2_OK` is *set* by the game at `0x00A47A38` after it checks the local option `FUT_ENABLE_MENU` (`0x00511530`), so it is not server config. Treat the output as candidate keys only.
- `FUT_URI` (`0x00A8F0F0`) is read as a string and opened with `ShellExecute "open"`: a web link, not the FUT backend.
- FUT-relevant default worth noting: `FUTDYNAMICMESSAGES_URL_BASE = http://89.234.41.144:8080/onlineAssets/2012/fut` (hardcoded default, HTTP). This is a likely later FUT HTTP dependency.
- **Next audit targets (pointer-returning lookups):** Rooms `selectViewUpdates` (room views by name), Stats `getStatGroupList`/`getKeyScopesMap`, `OSDKSettings::fetchSettings` (LSIN/LSST by id).

### 2026-12-03 — Round 6: third crash, one level deeper again
- **Live:** the `UACCT` view is now found. New crash, `FIFACrashDump_..._16.19.56.dmp`: `C0000005` at **`0x0069EBAE`**, same function `0x0069E9C0`. `view->vtbl[0x1C]("O_SPAMEA")` returns null. Next the code would call `->vtbl[0x14](bool)`, a toggle setter, so `O_SPAMEA` is an integer setting.
- **Layout confirmed from the constructors and vector vtables (type slot `[7]`):**
  - `FetchSettingsResponse` (ctor `0x006C8DC0`): `LSIN` = `mIntegerSettingList`, struct list, 0x68-byte elements. `LSST` = `mStringSettingList`, struct list.
  - `SettingGroup` (ctor `0x00711850`): `LSET` = `mSettingList`, **list<string>** (type 1, 12-byte TdfString elements), naming the settings in the group. `LVWS` = `mViewList`, struct list.
  - Cause: views resolve ids against setting objects. We sent no settings (`fetchSettings` empty) and no `LSET`, so every lookup was null.
- **Fix:** `fetchSettings` returns all 89 non-group `O_*` ids from the image as `SettingInteger`. Every group's `LSET` lists all 89, and every view carries all 89 as view data. `LSST` is empty on purpose (no id is known to be string-typed). `MPVL` is omitted (its key/value types are unconfirmed).
- **Size:** the groups reply is 126,078 bytes, which uses extended-length framing. The client has `RecvBuf` plus `OverflowRecvBuf` (BlazeSDK's large-frame path). This is the first frame over 64 KB we've sent, so it's worth watching. **Waiting on a live test (both entry points).**

### 2026-12-03 — Round 7: fourth crash, the client owns some settings
- **Live:** `fetchSettings` (4,673 bytes) was accepted. The game crashed before requesting `fetchSettingsGroups`. Dump `..._16.22.58.dmp`: `C0000005` reading `0x2` at **`0x010A13D1`** (function `0x010A1330`). It looks up `O_LN` and `O_GM` in the `'stng'` subsystem, defines their options (languages, `CLASSIC_MATCH`/`TEAM_PLAY_MATCH`), then `O_GM->vtbl[0x80]()` returns `2` instead of its options object.
- **Walking the live objects in the full-memory stall dump:**
  - Manager `[0x3D2317C]` → registry `+0x1B0` (hash of FourCC → subsystem).
  - `'stng'` is object `0x0DACB644`, vtable `0x2F6E530`.
  - Its lookup `vtbl[8]` = `0x00632BD0`, a linear scan of `[+0x38]` (count `+0x3C`).
  - **44 settings exist before any server data.** All are class `0x02F6C8F8`, with the id inline at `+0x14` and the options object at `+0x30` (`vtbl[0x80]` = `mov eax,[ecx+0x30]`).
  - Among them are 22 `O_*` matchmaking ids: `O_NT O_GEO O_JS O_HM O_SS O_SD O_PR O_CP O_MYPT O_OPPT O_HV O_PM O_MIN O_MAX O_DSR O_RK O_DNF O_GM O_LN O_MYT O_OPT O_ARNA`. The rest are `FIFA*`, `SLVL`, `OSDK_clubId`, `OSDK_tourTier`, `M_HASH` and similar.
- **Cause:** sending client-owned ids in `fetchSettings` clobbered the local objects' options.
- **Fix:** `fetchSettings` now sends only server-owned ids (67). The 22 client-local ids are excluded (`settings::CLIENT_LOCAL`). Groups' `LSET` and views still reference all 89 ids by name.
- **Watch item:** view data for client-local ids carries `VAL "OSDK_ANY"`. If the game resolves view values against a setting's own option list (`O_GM` has only `CLASSIC_MATCH`/`TEAM_PLAY_MATCH`), that value may not match. **Waiting on a live test (both entry points).**

### 2026-12-03 — Round 8: fifth crash, wrong setting type
- **Live:** `fetchSettings` and the 126 KB `fetchSettingsGroups` reply were both accepted. The game reached `Stats::getKeyScopesMap`, then crashed. Dump `..._16.26.11.dmp`: `C0000005` at **`0x0063591A`** (refcount Release) on pointer `0x74617473` (ASCII `"stat"`).
- **Path:**
  - `'stng'` `vtbl[0x48]` = groups builder `0x00685610`. For each LGRP entry it creates a group (0xA8 bytes), looks up each `LSET` id with `vtbl[8]`, and calls `group->vtbl[0x18](setting)`.
  - That raises event 7, which reaches `'stng'` `vtbl[0]` = handler `0x006675E0`.
  - For `O_SG_USER` + `O_FWD_EMAIL`, the handler attaches an object at `setting+0x64` (`0x00653160`).
- **Runtime setting classes** (`'stng'` `vtbl[0x40]` = `0x00667200` builds them from FetchSettingsResponse):

  | List | Size | Ctor | Vtable | Tag `[0x0C]` |
  |---|---|---|---|---|
  | `LSST` | 0x6C | `0x00652BF0` | `0x2F6C2B0` | 0 |
  | `LSIN` | 0x4C | `0x00652370` | `0x2F6C150` | 1 |

  The vtable slots past `0x4C` mean different things per class.
- **Cause:** `O_FWD_EMAIL` is a string setting. We sent it as an integer (0x4C bytes), so `+0x64` was in the neighbouring heap.
- **Also seen in the stall dump:** the client creates the `MUPSET` set itself in `'stgm'` (one local entry before any server data, with arrays of 44 and 28).
- **Fix:** `settings::STRING_SETTINGS` holds `O_FWD_EMAIL` (DEF = account email) and `O_EGstat` (it calls a string-class method), sent in `LSST`. The other 65 server-owned ids stay `LSIN`.
- **Open:** most remaining ids (`O_TF_*`, `O_L3_*`, `O_TELEMETRY`, `O_WO_NEWS`…) are only used through `.data` tables, so their type is unconfirmed. A per-id vtable-offset heuristic was too noisy to decide. **Waiting on a live test (both entry points).**

### 2026-12-03 — Round 9: sixth crash, view pool exhausted
- **Live:** the `O_FWD_EMAIL` type crash is gone. The groups builder got into its views loop. Dump `..._16.31.03.dmp`: `C0000005` writing to `0x73` at **`0x0066F3B9`**.
- **Path:** a view object (0x120 bytes) is allocated from `stgm`'s embedded pool (`stgm+0x70`, alloc `0x0061BAC0`). That function pops the last of a fixed array of preallocated blocks and **does not check for empty**. At stall time the pool had `0x20` = 32 blocks. With 30 server views plus the client's own, it ran dry: the index went to −1 (`edx=FFFFFFFF`) and it returned junk (`0x73`).
- **Real layout, from the lookups:**
  - `MUPSET` is a top-level group (`stgm->vtbl[0x14]`) that the client creates itself (seen in the stall dump). `INV` is a view inside it (`0x006ACC2C` → `0x006ACC3C`). Both are client-owned.
  - `UACCT` and `UGEN` are views of `O_SG_USER` (`vtbl[0x38]` at `0x0069EB88`, `0x0068A613`).
  - `ULCKR` is the locker view, placed in `O_SG_LCKR`.
- **Fix:** groups now carry only the real views:
  - `O_SG_USER`: `UACCT{O_SPAMEA, O_SPAMPART}` and `UGEN{O_FWD_EMAIL, O_EGstat}`
  - `O_SG_LCKR`: `ULCKR{O_L3_*}`

  View values match each setting's type. `LSET` lists stay complete (they passed live). The groups reply dropped from 126,078 to 6,573 bytes.
- **Lesson for the no-empty rule:** fill everything the client *looks up*, but the client also has fixed capacities (pools). Over-filling can crash just as gaps do. Mirror the real layout where the code reveals it.

### 2026-12-03 — Round 9 confirmed live
- No crash on either entry point. Both sessions complete setup and keep pinging. Issue #2 is resolved. The follow-on service errors are issue #3.

## Issue #3 — Online features report "unavailable" (FUT, EAS, MOTD)
**Status:** Investigating

**Symptoms (user, 2026-12-03, live):**
- Entering Ultimate Team shows "FIFA Ultimate Team EA servers are currently unavailable".
- "EAS servers are unavailable at this time" (EA SPORTS Football Club).
- The main-menu MOTD reads "There was a problem accessing the server, you can try again by accessing the 'hospitality options menu'".
- No crash.

**Evidence (log `blaze-1796315568.log`):**
- No traffic reached the 80/443/44125 listener, and the DNS cache has no EA host names. The game stayed on Blaze, so the missing pieces are Blaze replies.
- Unhandled at login: `Clubs 0x0A28` (empty), `Component 0x000E cmd 1` (empty), and three more empty replies:
  - `UserSessions 0x0018` = `resetUserGeoIPData`
  - `UserSessions 0x000D` (a 13-name user lookup)
  - `Authentication 0x0020` = **`listEntitlements`**, request `GNLS=[FIFA13PCBoxContent]`
- On entering UT: `Clubs 0x0514` = **`findClubs`**, then `0x0640` = **`getInvitations`**. Both replies were empty.

**Clubs command names** (switch `0x011EF790`): 0x44C createClub, 0x4B0 getClubs, 0x514 findClubs, 0x51E findClubs2, 0x578 removeMember, 0x5DC sendInvitation, 0x640 getInvitations, 0x8FC postNews, 0x960 getNews, 0x9C4 setMetadata, 0x9CE setMetadata2, **0xA28 getClubsComponentSettings**, 0xA5A transferOwnership, 0xA8C getClubMembershipForUsers, 0xAF0 sendPetition, 0xB54 getPetitions, 0xBB8 acceptPetition.

**Entitlements (round 1):**
- **Enum tables:**
  - EntitlementType (`0x305E500`): UNKNOWN 0, ONLINE_ACCESS 1, TRIAL_ONLINE_ACCESS 2, SUBSCRIPTIONS 3, PARENTAL_APPROVAL 4, DEFAULT 5.
  - Status table `0x305E470`: UNKNOWN 0, ACTIVE 1, BANNED 2…
  - A second table at `0x305E530`: PENDING 1, ACTIVE 2…
- **Entitlement TDF offsets:** TAG +0x10, GNAM +0x1C, PJID +0x28, VER +0x34, UCNT +0x38, PRID +0x3C, GDAY +0x48, TDAY +0x54, **STAT +0x60**, TYPE +0x64, PID +0x68, ISCO +0x70, STRC +0x74, PRCA +0x78, DEVI +0x7C.
- **FIFA's scan at `0x010FBAC0`** counts an entitlement when GNAM == `FIFA13PCBoxContent`, TAG is non-empty, **STAT == 1** and PRID is non-empty. So the game's own check makes ACTIVE = 1.
- **Content tags in the image:** `FIFA13_FUT_PREORDER`, `FIFA13_EASFC_PREORDER`, `FIFA13_ADIDAS_PREORDER`. Online-pass strings: `OsdkOnlinePass` component, `ONLINE_ACCESS`.
- **Fix:** `listEntitlements` returns `ONLINE_ACCESS` (type 1) plus the three content tags (type 5). All are in `FIFA13PCBoxContent`, with STAT 1, PRID `FIFA13_0000` and PJID `FIFA13`. **Waiting on a live test.**

**FUT pre-entry check `0x008F0DA0`** returns a bitfield, which `0x00A47A4A` turns into a popup:
- bit 1: a content item with key `fut_version`.
- bit 4: version ≠ `FUT/OVERRIDE_VERSION` (update).
- bit 2: ownership state `+0x154`.
- bits 8/0x10/0x20: other flags.

Mapping each bit to its popup is the next step.

**Next:**
- `getClubsComponentSettings` (`ClubsComponentSettings{AWST DMNS<ClubDomain> REST MXEV MXRV PUHR SOVR STRT CLDS}`): needs FIFA's club domain ids. Likely behind the EAS error.
- `findClubs` / `getInvitations`: an empty result may be correct for a first-time user, but confirm what FUT expects.
- Component `0x000E`.
- MOTD source.

#### 2026-12-03 — Round 2: entitlements weren't enough; the FUT gate is a downloaded config file
- **Live:** same UT error. This run never reached `findClubs`, so the popup fires before any FUT Blaze request.
- **Popup logic (`0x00A47A4A`)**, using the bits from `0x008F0DA0`:
  - If `!(bits & 0x10) || (bits & 0x20)`: **`ENTER_FUT_POPUP_TRY_AGAIN_LATER`** (the observed error).
  - Else if `!(bits & 1)`: go-to-store.
  - Else if `!(bits & 4)`: `0x008F0FB0` gives `ENTER_FUT2_OK` or `OSDK_CLUBS_LOAD_ERR`.
  - Else: download update, or delete-FUT/try again.
- **Bit `0x10`** requires FUT-adapter flags `+0x14D=1`, `+0x14E=0`, `+0x14F=0` and `+0x13C=0`. Bit `0x20` comes from `+0x150`.
- **`0x00984EC0`** (Fut2Adapter vtable `0x2FA92E4` slot `0x24`) sets `+0x14D=1` and parses an XML document for **`<FutCfg>`** (contents parsed by `0x00982DE0`). Unless that fills `+0x11C`, `+0x120`, `+0x140` and `+0x148`, it sets `+0x13C=1`.
- **Feed:** it is fed by a file-download callback `0x008F1320` for a file named `fut*`. Success posts `FUTCfgFileDownloadResult=SUCCESS`, failure posts `FAIL`.
- **Download source:** the EASW game-file service. URLs are read at `0x00708600` from the merged client config: `OSDK_EASW_AUTH_URL`, `_REQ_URL`, `_MEDIA_URL`, `_EVENT_URL`, `_GF_FILE_URL` (64-byte buffers, default empty). Our config maps were empty, so there's no URL, the download fails at once, and no HTTP traffic appears (matches observation).
- **Fix (discovery step):** every `fetchClientConfig` map now carries the five EASW URLs (`http://127.0.0.1/easw/{auth,req,media,event,gf}`). The raw listener on port 80 will log the exact requests, including the FUT config file name. Then we serve a FutCfg document; its schema comes from `0x00982DE0`.
- **Also noted:** `http://89.234.41.144:8080/onlineAssets/2012/fut` is a hardcoded raw-IP default (`FUTDYNAMICMESSAGES_URL_BASE`), so a hosts redirect can't catch it. The loader DLL or a config override will handle it.

#### 2026-12-03 — Round 3: the FUT config comes from the routing service, not EASW
- **Live:** same UT error, and still no HTTP traffic. The EASW URLs are never read on this path (log `blaze-1796316213.log`).
- **Real path:**
  - The download request `0x009169A0` asks the GameServices file router (service id `0x0B7589D6`, class vtable `0x2FCC5A0`) for service `"fut"`.
  - The router's table comes from `ROUTINGCFGFILE_URL`. Ours is empty, so it falls back (`0x00B83920`) to the local `cfgrouting.xml` in `data7.big` (BIG4 archive, chunkzip/raw deflate). It maps:
    ```xml
    <file service="fut" type="network" osdkVar="FUTBOOTCFGFILE_URL" defaultFile="futBoot.xml"/>
    ```
  - The URL is the config value of `osdkVar`, with `defaultFile` appended unless the value already contains it (`0x00B7B540`).
  - We never sent `FUTBOOTCFGFILE_URL`, so the request failed at once. `0x009169A0` then sets `+0x14E`/`+0x14F` = 1, which clears gate bit `0x10` and shows "try again later".
- **`futBoot.xml` schema** (parsers `0x00982DE0` → `0x0097E820` → `0x009781C0` → `0x00973E90`/`0x0096C410`/`0x008F11D0`):
  ```xml
  <FutCfg>
    <cfgVersion>N</cfgVersion>                      <!-- +0x140, != 0 -->
    <futDlc><fut12>
      <minorVersion>N</minorVersion>                <!-- +0x11C, != 0 -->
      <bootString>s</bootString>                    <!-- +0x12C -->
      <futNotAvailable>0</futNotAvailable>          <!-- +0x150 → gate bit 0x20 -->
      <key><dimeUniqueId>hex</dimeUniqueId>         <!-- +0x148, != 0 -->
           <futKeyType>N</futKeyType></key>         <!-- +0x154; 0 = no key check -->
      <revision><futSubVersion>N</futSubVersion>
        <Language><dimeUniqueId>hex</dimeUniqueId>  <!-- +0x120 if futSubVersion == minorVersion, != 0 -->
                  <size>N</size></Language>          <!-- +0x128 -->
      </revision>
    </fut12></futDlc>
  </FutCfg>
  ```
- **Gate bits (`0x008F0DA0`), fully decoded:**
  - `1`: an installed DLC package has a `fut_version` property. Ours: `dlc\dlc_CardsDLL\info.dlc` (package `FUTDLC01`, `fut_dll=CardsDLL`, `fut_version=1`).
  - `4`: installed `fut_version` ≠ `minorVersion` (unless `FUT/OVERRIDE_VERSION`), which leads to "download update".
  - `2`: `futKeyType == 0`, or the key check passes.
  - `8`: the Language content id is installed.
  - `0x10`: config downloaded and valid.
  - `0x20`: `futNotAvailable`.
  - **Popup:** no `0x10` or has `0x20` → try again later; no `1` → store; has `4` → download update; else `0x008F0FB0` (local: loads `cards0.big` from the `fut_dll` package) → `ENTER_FUT2_OK`.
- **Fix:**
  - Every client config map now has `FUTBOOTCFGFILE_URL=http://127.0.0.1/fut/futBoot.xml`.
  - The Blaze server has a real HTTP responder on port 80 (`server/blaze/src/http.rs`). It serves `futBoot.xml` with `minorVersion=1` (matches the installed DLC), `futNotAvailable=0`, `futKeyType=0`, and this project's own non-zero content ids.
  - Every HTTP request is logged; unknown paths get 404 and are logged `UNHANDLED HTTP`.
  - The raw listener now covers only 44125/443.
  - **Waiting on a live test.**

#### 2026-12-03 — Round 4: past the gate; FUT's web login needs an EA SPORTS World session
- **Live:** new popup, "We are sorry but there has been an error connecting to FIFA 13 Ultimate Team. You will be returned to the FIFA 13 Main Menu." The game fetched `futBoot.xml` (200) and passed the entry gate. No further Blaze or HTTP request followed, and there were no DNS lookups.
- **FUT's own code** is in the installed DLC `dlc\dlc_CardsDLL\dlc\CardsDLLzf.dll` (not encrypted; mapped to `dumps/cards/` by `tools/re/cards.py`):
  - **Web API:** base `FUT_RS4_BASE_URL` (default `http://easw.easports.com:8099/`, not redirected), with per-module/call overrides `FUT/MODULE_BASEURL_%s`, `FUT_RS4_APIURL_%s`, `FUT/SINGLE_BASEURL_%s` and `FUT_RS4_URL_%s` (`0x10052910`). Paths are `ut/auth`, `ut/%s/user`, `ut/%s/item` and so on; the call table at `0x10188068` has 84 calls (Authentication, Login, CreateUser, GetUserInfo, ...).
  - **Login body** (`0x10068A00`): isReadOnly, priorityLevel, `sku=395A0001`, `nucleusPersonaPlatform=pc`, clientVersion, nuc, nucleusPersonaId, nucleusPersonaDisplayName, locale, `method=cas`, deviceId, macAddress, and `identification{EASW-Session, EASW-Token}`.
  - The session and token come from the game's EA SPORTS World client (subsystem `'spwd'`, vtable `0x2F7AAE0`, `vtbl[0x40]`/`[0x44]`). Both return null unless `spwd+0xBF38 != 0`. With no session, FUT jumps past the request (`0x10068D1A`), sends nothing and shows the error.
- **EASW login** (`0x006DC250`):
  - Request: POST `<OSDK_EASW_AUTH_URL>/v2/authentication…` with `email`, `password`, `namespace=cem_ea_id`, `display_name`, `authType=ENGINE`, `skuid`, `locale`, and header `EASW-Version: 2.0.5.0`.
  - Completion (`0x006DC5A0`) reads only the response **headers** (0x300 bytes) into parser `0x006F8330` (`spwd+0x30`).
  - **Success** = a non-empty `EASW-Token` header. The parser then stores `EASW-Session` (max 0x44) and `EASW-Nucleus-Persona`, posts `LOGIN_SUCCESS`, and sets `spwd+0xBF38=1`.
  - Renewal: `<AUTH_URL>/extension`, same headers, parser `0x006F8660`.
- **Why it never ran:** before building the request, `0x006B8680` checks the game locale against `OSDK_EASW_ALLOWED_LOCALES`, a comma-separated list of 4-character patterns where `*` matches any character. The built-in default `"----"` matches nothing, so the login bails out. The enable state `spwd+0xBF34` was already 2 in the stall dump, so that guard isn't the problem.
- **Fix:**
  - Every config map now has `OSDK_EASW_ALLOWED_LOCALES=****` and `FUT_RS4_BASE_URL=http://127.0.0.1/futweb/`.
  - `http.rs` answers `/easw/auth/v2/authentication*` and `/easw/auth/extension` with 200 and `EASW-Token`, `EASW-Session`, `EASW-Nucleus-Persona` (the persona id) and `EASW-Userid` headers.
  - FUT web calls (`/futweb/ut/...`) are logged as UNHANDLED 404 for now. Their request format is the next step, captured from the game's own request.
  - **Waiting on a live test.** This may also clear the EAS "unavailable" error, since EAS FC is the same EASW service.

#### 2026-12-03 — Round 5: EASW login works; FUT's web login captured
- **Live:** same "error connecting to FIFA 13 Ultimate Team" popup, but the traffic changed (log `blaze-1796317072.log`):
  - The **EASW login succeeded.** The game posted `/v2/authenticationNucleusPersona` (form body: `nat`, `namespace`, `display_name`, `authType=ENGINE`, `skuid=395A0001`, `locale=en_US`), got our headers, and moved on to EASW calls: `GET /req/sku/395A0001/configuration`, `GET /req/personas/<id>/sku/395A0001;full`, `POST /event/.../event` (presence XML), `POST /req/.../online_stats` (SKILL/DNF/TIMEZONE), `POST /req/personas/<id>/buddies` (the Origin friends list). All got 404 for now.
  - **FUT's web login fired:** `POST /futweb/ut/auth`, `Accept: application/json`, with JSON body `{"isReadOnly":false,"priorityLevel":5,"sku":"395A0001","nucleusPersonaPlatform":"pc","clientVersion":2,"nuc":<persona>,"nucleusPersonaId":<persona>,"nucleusPersonaDisplayName":..,"locale":"en-US","method":"cas","deviceId":..,"macAddress":..,"identification":{"EASW-Session":..,"EASW-Token":..}}`. It got 404, hence the popup.
- **`ut/auth` reply** (CardsDLL parser `0x10068780`, key ids from `0x10068010`):
  - `sid`: string, stored at `+0xB18`.
  - `serverTime`: `YYYY-MM-DDTHH:MM:SS`, digits read at offsets 0/5/8/11/14/17.
  - `lastOnlineTime`: recognised, not stored.
  - The reply is parsed only on request success (state 2, `0x10068980`); other states go to the error path `0x100680F0`.
- **Fix:** `http.rs` answers `ut/auth` with `{"protocol","ipPort","serverTime","lastOnlineTime","sid"}`. The next FUT calls will appear in the log as UNHANDLED. **Waiting on a live test.**
- EASW content replies (configuration, persona profile, event, stats, buddies) are still 404. Their XML formats come next, probably behind the EAS error.

#### 2026-12-03 — Round 6: ut/auth accepted; a 30 s hang on the trusted-device check
- **Live:** same popup, now after about 30 s of loading (log `blaze-1796317218.log`).
- `ut/auth` was answered (200), and FUT moved on to `GET /futweb/ut/game/fifa13/phishing/trusteddevice?deviceId=<id>`. It sends the session as header **`X-UT-SID: <sid>`**.
- **Server bug:** FUT's ProtoHttp ends its last header with a bare LF before the blank line (`Accept-Encoding: gzip\n\r\n`). `http.rs` only looked for `\r\n\r\n`, so it never saw the end of the request. The game timed out and closed after about 30 s ("closed mid-request" in the log). Fixed: the header end is now `\n\r\n` or `\n\n` as well. Replaying the exact request now gets an immediate reply.
- **FUT JSON parsing:** FUT parses responses with one global, sorted key table at CardsDLL `0x101890F8` (559 names). A handler looks up each key's index (`0x10055330`) and switches on it.
- **Trusted-device reply** (handler `0x100C22D0`): booleans `trusted` (index 0x205, stored at +0x20), `changed` (0x4F, +0x21) and `exists` (0x9F, +0x22). HTTP 503 is special-cased in `0x100C22B0`. Served: `{"trusted":true,"exists":true,"changed":false}`, a trusted device with an existing security question, so FUT should skip the question flow. **Waiting on a live test.**

#### 2026-12-03 — Round 7: trusted-device passed; the security question is next
- **Live (log `blaze-1796317443.log`):** `ut/auth` 200, then `trusteddevice` 200. 50 ms later, with no user input, the UI asked for `GET ut/game/fifa13/phishing/question?deviceId=..` and got 404. FUT then logged out (`POST ut/delete/auth`) and showed the popup.
- **The flow is driven by the FUT Flash UI** (script functions `RetrieveTrustedConsoleList`, `GetPhishingQuestion`, `ValidatePhishingAnswer`, `SetPhishingAnswer`, `GotoSecurityQuestion`; native call objects are built in `0x100EDA60`).
- **Replies, from the parsers:**
  - `question` (`0x100C1EF0`): ints `question` (key 0x176, stored at +0x20), `attempts` (0x16, +0x24) and `recoverAttempts` (0x17F, +0x28).
  - `validate` (`/validate?deviceId=&answer=`, `0x100CAE60`) and set-answer (`/question?deviceId=&question=&answer=`, `0x100CAB60`): the body isn't parsed; HTTP 200 is enough.
  - There's no phishing token header; FUT only knows `X-UT-SID` and `X-UT-VALIDATE`.
- **Fix:**
  - `question` → `{"question":1,"attempts":5,"recoverAttempts":20}` (attempts left, as in the later FUT web API).
  - `validate` → 200 `{}`; `ut/delete/auth` (logout) → 200 `{}`.
  - If the UI shows a security-question screen, any answer is accepted. **Waiting on a live test.**

#### 2026-12-03 — Round 8: phishing passed; game settings next
- **Live (log `blaze-1796317647.log`):** `auth`, `trusteddevice` and `question` all returned 200, with no question prompt. Then `GET ut/game/fifa13/settings` got 404, followed by logout and the popup.
- **Settings reply** (CardsDLL `0x100C9030`): key `configs` is a list of `{type: string, value: number}`, matched by name:
  - `maximumTradePileSize` → +0x20
  - `getOperationTimeoutSec` → a timer (×1000 ms)
  - `clubCreateThreshold` → +0x24
  - `fifaPointsCancelTransactionFix` → +0x28
- **Served:** 30, 60, 0 and 1 respectively. **Waiting on a live test.**
- **Tooling:** `tools/re/cards.py resp <RS4:...Response>` finds a response class's parser and names the JSON keys in its switch. There are 82 response classes. User info (`0x1005AA50`) is large and nested, with currencies `coins`/`points`, `actives`, `preOrderPacks`/`recoveredPacks`, `reliability` and more. It's decoded once FUT asks for it.

#### 2026-12-03 — Round 9: settings passed; user info next
- **Live (log `blaze-1796317785.log`):** settings 200, then `PUT match/reset` 404 and `GET ut/game/fifa13/user` 404, followed by logout and the popup.
- **Status mapping** (`0x100B6600`, names from `0x10076B50`): success is 200/204; 465 is error 1 `CARDS_CB_ERR_NO_USER_INFO`; 404 is an unknown error.
- **Change:** `GET user` returns 465 (no club yet). **Waiting on a live test.** The expected next call is club creation.
- **Still open:** `PUT match/reset` is still 404. Its parser (`0x100C62C0`) reads key `reset`; the value type is not decoded yet.

#### 2026-12-03 — Round 10: new-player path confirmed
- **Live (log `blaze-1796317926.log`):** the 465 on `user` was accepted. FUT went on to `GET user/historical` (404), with no logout afterwards.
- **`user/historical`** (parser `0x100C3510`): `clubName` and `clubAbbr` strings, `isReturningUser` bool (`+0x50`). Served: `FUT13 FC`, `F13`, false.
- **`match/reset`** (parser `0x100C62C0`): `reset` bool (`+0x20`). Served: false.
- **Waiting on a live test.**

#### 2026-12-03 — Round 11: inside FUT; user actions next
- **Live (user: "we got in but got an error"; log `blaze-1796317980.log`):** `match/reset`, `user` (465) and `user/historical` were accepted. Then `GET user/action?actionType=` got 404, and FUT showed an error and logged out about 10 s later.
- **Reply** (parser `0x100BFC80`): `actions` is a list of `{actionType}`. `INTRO_DONE` or `CHARITY_MATCH_PLAYED` sets the flag at `+0x20`.
- **Served:** an empty list, the true state for a new player, so FUT's intro should run. **Waiting on a live test.**
- Action names also in the DLL: `ICEBREAKER_{ENGLISH,FRENCH,GERMAN,ITALIAN}_CAPTAIN_SELECTED` and `ICEBREAKER_ARGENTINIAN_SELECTED`. These belong to the captain-selection intro; the server will need to store actions the game reports.

#### 2026-12-03 — Round 12: the captain intro needs EA's content server
- **Live (log `blaze-1796318050.log`):** `user/action` was accepted. Nothing else reached the server, and FUT logged out about 10 s later.
- **Cause:** the intro screen (`futPackSelect`) next asks for `packs/icebreaker/icebreakerpacklist.json` (class vtable `0x10180DCC`) from the **content** base URL, not the web API. That base is `FUTDYNAMICMESSAGES_URL_BASE` + `/fut/`; without the key it is `http://content.lt.easfc.ea.com:8080/onlineAssets/2012/fut/` (`0x10052C51`–`0x10052D79`). The server never sent the key. The executable also uses it for dynamic messages, so it may be the main-menu news error as well (unconfirmed).
- **Pack list** (parser `0x10159F40`, entry `0x10159AB0`): `packList` of `{id, image, formation, manager, squad[23], squadActives[6], kicktakers[6], itemList[10], bidPrices[10], buyoutPrices[10]}`. `image` 0–4 selects the captain art. Captain order (switch `0x100722B5`): French, English, Argentinian, German, Italian.
- **Card ids:** the client resolves `id & 0xFFFFFF` against `carddbid` in its own database (`0x1005660E`); other card types are found by looking the id up in their tables (`0x10054430`).
- **Card database:** `data/db/cards_ng_db.db` in `cards0.big` (t3db, stored raw): 11,048 player cards (`carddbid` = player id), plus managers, kits, badges, stadiums and balls. Every player row is a base version, so TOTY and other special cards are not in it. Reader: `tools/re/t3db.py`.
- **Change:** the config key now points at `http://127.0.0.1/content`, and `server/blaze/src/cards.rs` builds five captain packs from the install: the nation's best player plus silver teammates in a 4-4-2.
- **Assumed:** `kicktakers` has no reader in the squad builder, so it holds squad player ids; the meaning of `id` is unconfirmed (1–5). **Waiting on a live test.** The intro also names `loc/%s/icebreaker.%s.xml`, not yet served.

#### 2026-12-03 — Round 13: captain choice needs the intro text file; whole web API extracted
- **Live (user: error as soon as a captain is picked; log `blaze-1796318533.log`):** the captain packs were accepted. On selection, `GET content/fut/loc/PC/icebreaker.ENG_US.xml` got 404. `leaderboards.ENG_US.xml` was also asked for earlier and got 404.
- **Format** (`0x10155E60`, `0x10155D10`): `<message_set target="fut-locstrings">` holding `<locstring id="...">text</locstring>`.
- **Served:** the five captain names (`FUT_IB_CAPTAINNAME_0`-`4`) from the install's database (compressed strings are Huffman-coded UTF-8). The leaderboards file is empty because no leaderboard categories are offered yet.
- **Also added:** `user/action/<NAME>` records the action (`server/data/fut_actions.txt`) and `user/action` returns what was recorded.
- **Full API pass (user request):** `re_notes/fut_web_api.md` lists all 84 calls with base paths, the path suffixes and the JSON shape of every reply parser, generated by `tools/re/futapi.py --markdown`. Spot-checked against the hand-decoded settings, history, phishing and action parsers; other shapes are unconfirmed until accepted live. HTTP methods are not extracted.
- **Waiting on a live test.** Next on the new-player path, from the DLL: record the captain choice, show the pack, then club creation (`POST ut/game/fifa13/user`), which needs saved club state (issue #5).

#### 2026-12-03 — Round 14: empty pack, then a crash: wrong pack ids
- **Live (user: "the pack was empty"; dump `FIFACrashDump_CL1217703_2026.12.03_17.30.25.dmp`):** access violation reading null at `fifa13.exe` `0x009E4449`: the formation-name lookup (`0x004754B0`) found no formation for the squad.
- **Cause** (`0x100EAB42`): on selection the client picks pack id `3 * captain + random(0..3)`. The server sent ids 1-5, so most captains found nothing; the code then reads past the end of the list (formation id from `+0x20`), giving an empty pack and a bad formation. `0x100EC140` picks the charity-match opponent from the packs outside the chosen captain's three (divides by that count).
- **Fixed:** 15 packs, ids 0-14, three per captain with different teammates. Checked: `f442` maps to formation 16 (table `0x10173310`), which is 4-4-2 in the database. `image` only builds store artwork paths. **Not yet confirmed live.**
- **Tools:** `tools/re/crashinfo.py` (dump summary), `tools/re/exedis.py` (disassemble `fifa13.exe` from the memory image).
- **Open:** `GET content/tutorials` (main game, `FUTDYNAMICMESSAGES_TUTORIAL_MSG_URL`) gets 404; the game carried on.

#### 2026-12-03 — Round 15: every card a striker: `itemList` is the practice auction
- **Live (user: "why is every single player a st"):** captain packs now load. Log `blaze-1796319238.log`: no crash, the game waits in the intro.
- **Cause:** the pack's `itemList` is the practice auction's player list. `0x100E7B40` gives all ten the position of formation slot 10 (`push 0xa` at `0x100E825D`), and `GetFakeAuctionPlayers` (`0x10071D70`) lists them. The server sent the captain and nine squad mates, so keepers and defenders showed as ST.
- **Squad cards:** slots 0-10 take the formation slot's position, 11-22 look it up in the database (`0x100E0110`). Card position is item offset `+0xF6`; position codes table `0x10173258` (0 GK … 25 ST).
- **Club items** (`0x100E7E0B`): the user's squad skips `squadActives[1]`, the opponent's skips `[0]`. Read as: user badge, opponent badge, home kit, away kit, stadium, ball. The server had sent one badge, two home kits (away kits are category 3, ids from 6400000) and two balls.
- **Fixed:** `itemList` is ten silver strikers not in the squad; squad slot 10 is empty for the auction winner; actives in the order above.
- **Inferred, not confirmed:** that slot 10 is the empty one (from the forced position and the `FUT_IB_SQUAD_HELP_EMPTY_SLOT` tutorial) and that entries 0/1 are badges. The charity-match opponent is built from the same packs, so it also has slot 10 empty; watch the match.

#### 2026-12-03 — Round 16: charity match crash: the opponent needs a full eleven
- **Live (user: crashed facing the opponent, who had an empty ST slot; dump `FIFACrashDump_CL1217703_2026.12.03_17.42.15.dmp`):** the auction and squad screens were passed. Null read at CardsDLL `0x100A614B`.
- **Cause:** `0x100A5FC0` (match preview) finds players in the **opponent's** squad by formation position and reads them without a null check. The opponent is built from the same packs, so round 15's empty slot 10 hit it.
- **Round 15 was wrong about the empty slot:** the intro squad screen's script (`futintrosquad`) calls `BuildSquad`, then `FUT_SquadManagement` `GetSquadLineup` / `RemovePlayer`: the client empties the slot itself, and the auction adds the winner with `AddPlayerToSquad_IceBreaker`. The server must send all 23. (Which index is removed was not decompiled.)
- **Fixed:** squads are full again; auction strikers and club item order from round 15 stay. **Not yet confirmed live.**

---

## Issue #4 — FIFA 09 Ultimate Team revival
**Status:** Roadmap Idea

- **Requested (user, 2026-12-03):** FIFA 09 UT was the first Ultimate Team, and they never got to play it.
- **Platforms:** the mode was downloadable content for PS3 and Xbox 360 only, released 19 March 2009 ([Wikipedia](https://en.wikipedia.org/wiki/FIFA_09), [EA news](https://ea.com/news/fifa-09-ultimate-team-available-for-download)). The PC release of FIFA 09 did not get it.
- **What that means:** the FUT 13 work doesn't carry over directly. It needs a console build and a way to run it (an emulator or console hardware), the Ultimate Team DLC itself, and fresh research into its servers. Nothing has been checked beyond the platforms.
- **Not started.** FIFA 13 comes first.

---

## Issue #5 — FUT club data: coins, stats, FIFA Points, card catalogue
**Status:** Open

- **Requested (user, 2026-12-03):** these are expected to fail in turn and need to work: coins, stats tracking, FIFA Points (to be free), the roster of available cards, and TOTY and other special cards.
- **Needed:** saved server-side club state (coins, points, record and stats, owned cards, squads) in place of fixed replies. FIFA Points are free, with no payment involved. The card catalogue is read from the player's own install at runtime; no EA data ships with the mod.
- **Not started.** The first-run intro comes first (issue #3).

### 2026-12-03 — Saved club and starter squad (static work, untested live)
`server/blaze/src/club.rs` handles `POST user` (create), `GET user`,
`user/credits`, `hub`, `squad/list`, `squad/active`, `squad/0`,
`clientdata/pileSize`, tutorial and manager-quest data, `purchased`,
`tradePile`, `watchList` and `ut/delete/.../user` (reset). The club is saved in
`server/data/fut_club.txt`; delete that file to start again.

From research: 22 bronze players, a manager, 7 contracts each, 500 coins (one
source; another says 0). Project choices: which players, kits, badge, stadium
and ball, and 100,000 free FIFA Points.

Assumptions to check live:
1. The 23rd squad place is left out of `players`, not sent as an empty card.
2. Card ids: the club makes its own item ids (1000+ players, 2000 manager,
   3000+ club items).
3. Captain and all six kick takers are the first striker.
4. Pile key 4 is the watch list.
5. `rating`, `discardValue`, `morale`, `fitness` and the zeroed stats are
   accepted as sent.

Update: squad saving and the player search (`club`) are now handled. The
search's `type` values are not traced (it serves players for `player`, `1` or
none) and its position and level filters are ignored.

Not done: consumable contract cards in the starter
pack (their `itemType` is untraced), matches, store, market, `utStats`.

### 2026-12-03 — Matches (static work, untested live)
`match` calls: starting returns the squad, ending pays coins once and updates
the record. Rewards (`matches.rs`): 325 for finishing plus a skill award from
the match stats, times 0.81 online or 0.53 offline (single web source).

Assumptions: the end call is a non-GET under `match` whose body has
`endReason`; the create reply's `squad` is the player's own. Not done:
contracts and fitness going down, tournaments, season progress.

### 2026-12-03 — Quick sell (static work, untested live)
`ut/delete/game/fifa13/item?itemIds=` removes players and pays the
quick-sell value. Assumption: `totalCredits` in the reply is the new coin
balance, not the amount paid. Managers and club items can't be sold yet.

### 2026-12-03 — Store (static work, untested live)
`shop.rs`: four packs, `store/purchasegroup`, the description file, buying
(`POST purchased`), the unassigned pile and moving to the club (`item`).
Bronze 400 and gold 5,000 / 7,500 are FUT 13 prices; the silver price, the
12-player contents and rare counts are project choices. Assumptions: the move
call is a non-GET `item`; the pack entry values not traced are accepted.
Buying without enough coins gets a 404, not the client's 470 message. No trade
pile, consumables or special cards yet.

### 2026-12-03 — Error after club creation
Live: `POST user` was accepted, then `GET club/stats/staff` got a 404 and the
game showed an error. Now served, with `club/stats/club`. Not yet retested.
`stats/year`, `stats/country/%d`, `stats/league/%d` and `stats/newcards` are
still unanswered.

### 2026-12-03 — Error entering with a saved club
Live (twice): `user` was accepted, then `userdata` and `store/transaction` got
404 and the game logged out after `clientdata/tutorialpopups`. Both are served
now (`store/transaction` state `NoTransaction`). Not yet retested.

### 2026-12-03 — Naming the club
Live: entry now passes, then `PUT user/club` {`clubName`, `clubAbbr`} got a
404. Saved now; the reply parser (`0x100CA7F0`) reads nothing. Rename is only
offered while the club still has the default name (the create request sent no
name). Not yet retested.

### 2026-12-03 — After naming the club
Live: the rename worked, then `purchased/items` got a 404. The client always
adds `/items` (`0x100C0390`, `0x100C2620`), so the store's buy path was wrong
too. Fixed, plus `clientdata/totw`. Not yet retested.

### 2026-12-03 — Hub reached; store softlock
Live: entry, hub, squad load and squad save work. The store softlocked. A
memory dump of the stuck game showed the store itself loaded (status 1, packs
filed 1/1/2) but waiting for the game's commerce service to be in state 5;
it was in 7, the state set by `DIME-DisconnectedState`. The game process had
stayed open through three server restarts, and dumps from fresh logins show 5.
Likely cause: restarting the server under a running game. **Not confirmed:**
retest the store with a freshly launched game.
Also served now: `eventfeed`, `clubUser`, `auctionhouse` (empty), and pack
artwork downloads are switched off. (Wrong: see "Store hang: cause found".)

### 2026-12-03 — Store hang: restart theory disproved
A fresh launch hangs the same way (dump `fifa13-stall-20261203-191845.dmp`).
Store view state 2, filed 1, store data status 1, packs filed 1/1/2; the
commerce engine (DIME) is in state 7, `DIME-DisconnectedSt`, with its offline
flag (`+0x60`) set. The earlier "server restarts caused it" note is wrong.

### 2026-12-03 — Store hang: cause found (static and dumps)
The store engine disconnects because its offer query fails: it asks Origin
about the 43 PC products in `dimecfg.xml`, and there is no Origin store to
answer. Details in `fut_client.md`, "The store engine". Fix in the server
(`dime.rs`): serve that file from the player's install with the PC offer ids
blanked. **Not yet tested live.**

Corrections: the "offline flag (`+0x60`)" in the last entry is set on every
entry to that state and proves nothing; and setting the pack artwork flags to
false did **not** stop the artwork downloads (the next session still asked for
`packs_backgrounds_1` to `4`).

### 2026-12-03 — Crash on opening the store (pictures)
Live: with the store engine fix the store got far enough to draw packs, then
crashed (`FIFACrashDump_CL1217703_2026.12.03_22.22.55.dmp`). The game
downloaded our `dimecfg.xml` that session. Cause: our 404 for the pack
pictures, which we had asked it to download by sending the image flags false.
Fixed: flags true, and no image request is answered 404. Details in
`fut_client.md`, "Pictures". **Not yet retested.**

### 2026-12-03 — "You can't currently add FIFA Points"
Live: the store opens, but trying to use FIFA Points shows that message. The
shown balance is the Origin wallet, not ours (`fut_client.md`, "FIFA Points").
At the user's direction the server now prices every pack at 0 FIFA Points.
**Not yet retested.**

### 2026-12-03 — First pack opened, then logged out of Ultimate Team
Confirmed live: the store opens, buying with FIFA Points works at price 0, the
pack's cards arrive and are saved. About 8 s after the new-items screen the
game sent `ut/delete/auth`. The only failures on that path were 404s for
`club/stats/newcards` (three times) and the leaderboard entry; both are now
answered. That they caused the logout is **unproven** until retested.

### 2026-12-03 — After the new-card and leaderboard replies
Live: back in Ultimate Team, the 12 pack cards (Messi, 94) are on the new-items
screen, no logout and no failed request. Consumables showed "FULL!"; pile size
key 3 is now sent. **Not yet retested.** "EAS FC Not Connected" is also shown.

### 2026-12-03 — Special cards
26 Team of the Season cards (90-97) entered from the user's FUTWIZ screenshots
into the local list. Packs can now hold them. **Not tested live**, including
the card design.

### 2026-12-03 — Full special card list
The user supplied a card spreadsheet; 1022 special cards (794 in-forms, 161
TOTS, 55 MOTM, 11 TOTY, 1 record breaker) are in the local list. **Not tested
live.**

### 2026-12-03 — Kicked from UT making a second squad
`POST squad` was unhandled (404). Squads can now be created, loaded, saved and
deleted (up to 15). Also added: the full FUT 13 line-up of player packs, and
harder odds. **None tested live.**

---

## Issue #6 — Online Seasons times out from the main menu
**Status:** Investigating: a fix is in the server, not yet tested live.

### 2026-12-03 — Round 1
Reported by the user. The server log shows the game's requests, each answered
with an empty reply: `findClubs`, `getInvitations`, `Stats::getStatGroup`
("H2HSeasonalPlay") and `Stats::getStatsByGroupAsync` (with an empty group
name, because our group reply was empty). The async call's values are meant to
arrive in `GetStatsAsyncNotification` (0x32), which was never sent, so the game
waited until it timed out.

Fix (`server/blaze/src/seasons.rs`): the stat group lists every season stat the
game looks up, the values follow in the notification with new-player numbers,
the two Clubs lookups answer "no club", and the `FIFA_H2H_SEASONALPLAY` config
returns ten divisions. The points per division are this project's own.

### 2026-12-03 — Round 2 (static)
`SPDivisionCount` traced and served (also the Clubs, FIWC and Bundesliga
variants). The reader (`0x010EDAC0`) takes one entity per division, ids from 1,
stat `count`, and stores it at `id - 1` in a 20-place array with only an upper
bound check, so an id below 1 is never sent. The count (100 per division) is a
placeholder number: there are no other players.

Still open: nothing saves season results.

---

## Issue #7 — Online notice and "OfficialK8 servers" naming
**Status:** Roadmap Idea

2026-12-03 (user): online modes should keep failing for now. Later: a custom
notice when someone tries to play online, and every mention of EA's servers or
of Origin across the game replaced with "OfficialK8 servers". Nothing built;
how the game's text is replaced (the game's files are never modified) is not
yet looked at.

---

## Issue #8 — Match types show errors in Ultimate Team
**Status:** Open

2026-12-03 (user): entering any match type gives an error. The server log shows
`GET tournament/list?active=true&count=99` and
`GET season/list?active=true&count=99` answered 404. Online play is meant to
fail for now (issue #7).

### 2026-12-03 — Lists served
The server now answers the season list, tournament list, tournament opponents
and saved progress, and reports Division 5 instead of 10 (FUT 13 has five).
**Not tested live.** Online modes are untouched.

### 2026-12-03 — Season list hung the game
Cause: an empty `timesWon` array (re_notes/fut_client.md, "Season list hang").
Removed. Tournament list not yet reached live.

### 2026-12-03 — Season screen crashed the game
The "no season yet" reply sent `data` as an empty string. The key is now left
out (re_notes/fut_client.md, "Competition saves"). **Not retested live.**

### 2026-12-03 — Still crashing: seasons and cups
Leaving `data` out was not enough (crash 23:44, `season/user?type=online`).
Now `seasonId` -1 for no save, cups with no save and online seasons are
refused, and `tournament/user/list` is answered. **Not retested live.**

---

## Issue #9 — Replace FIFA Points with a daily currency
**Status:** Partially Resolved: built 2026-12-04, untested in game.

2026-12-03 (user): FIFA Points will be replaced by a currency of our own that
players are given daily. Nothing built, and amounts and name are undecided.
Constraint found earlier (re_notes/fut_client.md, "FIFA Points"): the balance
the store shows for points comes from the Origin wallet, which the server
can't set. Showing a server-kept balance there likely needs the loader DLL
(phase 2) to answer that lookup, and renaming it belongs with issue #7.

2026-12-03 (user): every pack will then cost either coins or this currency.
So the free (0 points) pack prices are temporary: each pack gets a real price
in the new currency. The server can charge it, but the game checks the shown
balance before buying, so this waits on the same lookup.

2026-12-04 (user): "Ball Points": nothing sold, a daily amount and a small
reward per win; 2,500 when a club is first made. Chosen: 200 a day, 20 a win.
The logo is to be the FIFA Points one tinted blue. Built: server wallet and
prices, loader wording, balance and icon (loader.md). The icon was the hard part. It is a
texture inside compressed screen files (`playeridentity:22`,
`purchaseoptionspopup:6`, `cardstoreitem:30`; the `purchaseoptionspopup:33`
banner also reads "FIFA POINTS", and is left as it is), so it is recoloured as
the game hands it to Direct3D 9.

---

## Issue #10 — AI Players that make the transfer market live
**Status:** Roadmap Idea

2026-12-03 (user): players run by the AI that take part in the economy, so
auctions are active. **They must take part exactly as any other player
would.** They are called **AI Players** (user, 2026-12-07): that is the role
they play, and they are like any other player (earlier notes said "bots").

What that rules in (project reading, to confirm with the user):
- Each AI Player has its own club: coins, currency, cards, piles with the same
  limits.
- Cards exist only if someone got them the normal way (packs at the same odds,
  starter squad, rewards). No card is conjured for a listing.
- **AI Players never get free packs** (user, 2026-12-04). Whatever the player
  gets free (FIFA Points while they last, test packs) is closed to them: they pay
  for every pack in coins or earned daily currency.
- Coins are earned and spent under the same rules: same pack prices, same match
  rewards, the daily currency, quick sell values, 5% tax on sales, same
  auction durations and bidding rules. An AI Player can't bid more than it has.
- AI Players **do play matches** (user, 2026-12-03, correcting the first version of
  this note): the game's computer AI takes over for them, at a difficulty
  picked at random with weighting. Their results pay by the same reward rules.

Open: only the player's own game can put a match on screen, so how a match
between two AI Players is decided while no game is running it is not settled.

Needed first: the transfer market itself (search, list, bid, watch, trade
pile). Built 2026-12-03 with simulated sellers, which the AI Players would replace. Prices and durations known for FUT 13 are in
re_notes/fut13_game_design.md, "Transfer market".

---

## Issue #11 — Ship FUT13Enhanced as a drag-and-drop DLL
**Status:** Partially Resolved: the server and redirect are inside the DLL; not yet tried in game.

2026-12-03 (user): the mod is to be refactored as a DLL injected into the game,
or similar, so installing is dropping files beside `fifa13.exe`. Name: FUT13Enhanced
(single player for now).

Project reading, not yet decided: the server becomes part of a 32-bit DLL the
game loads (a stand-in for a system DLL it already imports, never a crack or
DRM file), runs in the game's process, and redirects the game's own lookups, so
no hosts file, no separate program and no admin rights. The same DLL is what
issues #7 and #9 need.

**2026-12-05:** done as read above, with `dinput8.dll` as the stand-in. The server
is linked into it, EA's names are answered with this PC from inside the game, and
the club, settings and logs are in `%APPDATA%\FUT13Enhanced` (user's choice).
Tested without the game (`re_notes/loader.md`). Left: a live run, then removing
the development machine's hosts block; a packaged release.

---

## Issue #12 — Input stops on the main menu after deleting the club
**Status:** Open: seen once (2026-12-04), cause unknown.

### 2026-12-04
- **Reported (user):** after deleting the club the game returned to the main menu and input stopped working altogether. Also reported: the prompt "already played the FIFA Ultimate Team Cup before, skip the setup?" (`FUT_SKIP_ICEBREAKER_FLOW`).
- **Server log (`blaze-1796416171.log`):** after the delete, `PUT clientdata/managerquest` and `clientdata/totw` got 404, then `delete/auth` 200, then only Blaze pings until the game closed about 2.5 minutes later. The game was still running.
- **Prompt:** shown by the captain-pick screen (`futpackselect`) after `GET user/action` reports the intro as played. The old server kept that record across a delete; it no longer does. No `user/action` request is in that session's log, so how the prompt appeared there is unexplained.
- **Suspects, neither confirmed:** the two refused saves (now accepted); the FUT13Enhanced `dinput8.dll`, in its first live session. To separate them: if it happens again, remove the DLL and repeat.

---

## Issue #13 — A scroll sound repeats on pause and during a match
**Status:** Open: reported 2026-12-04, cause unknown.

- User: a broken, repeating scroll sound when pausing in game, also present in
  the match.
- Server log around the match: nothing repeating (no requests at all after the
  match result until much later). Loader log: only icon tints. Game CPU about
  half a core.
- Not yet separated: the game itself, a controller holding a direction, the
  `dinput8.dll`, or Ultimate Team. Tests: pause a Kick Off match; unplug any
  controller; repeat with the DLL removed.

---

## Issue #14 — FUCM: FIFA Ultimate Career Mode
**Status:** Roadmap Idea

2026-12-07 (user): the long-term plan is FUCM, a hybrid of Ultimate Team and
Career Mode, with its own menu item. Career research is now the priority.

The design so far is in `re_notes/career_mode.md` §14. In short:
- Career transfers, loans and youth only, with no packs or coins. Every player
  is a UT-style card.
- Temporary special cards come from the career's own awards: in-forms from Team of
  the Week, TOTS from the league's Best Team, FUCM's own TOTY, Player of the
  Month and Record Breaker. Each of a player's first five special cards also
  raises up to five attributes and his potential for good.
- Chemistry works like UT's but grows with matches played together and fades
  over 60 gameweeks apart. Its effect is a little narrower than UT's.
- New cards are revealed with FUT's pack-opening animation. A youth player's
  reveal shows his potential card.
- Training uses a weekly plan and playable drills, with coaches from FUT 13's
  staff cards hired with the club budget.

2026-12-07: static research (`re_notes/career_mode.md` §7, §9 and §11). The
career's Lua scripts and their 394 native functions can be extended from the
DLL. The awards FUCM needs already exist in career.

Open before anything can be built (`career_mode.md` §13):
- where a player's attributes are read for a match, which special cards and
  chemistry both need;
- the in-memory database API;
- whether FUT's card and pack screens can be shown inside a career.

