# EA SPORTS Football Club (EASW)

Reverse-engineered from the decrypted `fifa13.exe` (2026-12-03). The server's
replies (`server/blaze/src/easw.rs`) are **not yet confirmed live**.

## Transport

- Login: `<OSDK_EASW_AUTH_URL>/v2/authentication` (`0x006DC250`); the game
  reads only the response headers (see `http.rs`).
- Session object, tag `'spwd'`: base URL at +0x540, response buffer at +0x640
  (0x8C00 bytes).
- Request headers: `EASW-Version: 2.0.5.0`, `EASW-Token`,
  `EASW-Nucleus-Persona`, `EASW-Session`, `EASW-Userid`,
  `EASW-Request-Signature`, `EASW-Content-Signature`.
- Send functions: `0x0065A650` (GET), `0x0065A7E0` (with body); `0x006DF470`
  wraps the latter.
- Error replies: `rest_error.code` or `rest_error-full.code` (`0x006B8400`).
  How the HTTP status picks success or failure is not traced.
- XML reader: `0x00FE5AD0` find (dotted path), `0x00FE5C80` next,
  `0x00FE5D90` text, `0x00FE5EE0` number, `0x00FE6250` / `0x00FE6320`
  attribute text / number.

## Calls

Paths are under the `OSDK_EASW_REQ_URL` (the event call uses the event URL).

| Call | Method and path | Request body | Reply parser: elements |
|---|---|---|---|
| configuration | GET `sku/<sku>/configuration` (live) | none | `0x006B80B0`: `sku_config` with `gameplay_triggers.trigger` (attrs `id`, `reward`, `max_occurances`), `game_avatar.head_silhouette` / `body_silhouette`, `notification` (attr `default_poll_interval`), `buffer_accomplishments` |
| buddies | POST `personas/<p>/buddies` (live) | `buddies.buddylist.buddy` (the friends list: private) | none |
| online_stats | POST `personas/<p>/sku/<sku>/online_stats` (live) | `online_statistics_create.stat` (`SKILL`, `DNF`, `TIMEZONE`) | none |
| profile_page | GET `.../profile_page;<view>` | none | `0x006B95F0` / `0x006DE240`: `profile-page-history.` accomplishment, trophy, credits-match, credits-accomplishment, item, news |
| playerhub | GET `.../playerhub;<view>` | none | no XML |
| bio | POST `.../bio` | `persona_bio_save.question` | error only |
| buddy list | GET `personas/<p>/buddies/<id>;full` | none | `0x00708880`: `buddies.buddylist.buddy` (attr `handle`) |
| onlineStatus | GET `.../onlineStatus?handles=a,b` | none | `0x006B9300`: `addressbook.buddy` (attrs `presence`, `handle`), `feed.c:control` |
| event | POST `.../event` (live, often) | Atom `entry`, category `presence` | `0x006B9400`: `feed.c:control` attrs `nextPresenceEventUpdateBestAfter` / `BestBefore` |
| summary | GET `.../sku/<sku>;summary` | none | `0x006B9520`: `persona_game_summary`: `handle`, `avatar.headshot` / `bodyshot`, `credits`, `cumulative_credits` |
| full | GET `.../sku/<sku>;full` (live) | none | `0x006DE560`: `persona_game_full`: `handle`, `credits`, `cumulative_credits`, `avatar`, `available_accomps.accomplishment` (numbers), `unlocked_items.item` |
| summary by persona | GET `...;summary?persona_type=<t>&empty_if_null=true` | none | `0x006B96B0`: summary fields plus `avatar.head_silhouette` / `body_silhouette` |
| accomplishments | POST `.../accomplishments` | `accomps.accomp` (`date`, `guid`) | `0x00708B90`: `widget-full.meta-data.credit-award`, `widget-full.notification` (`.body`, `.icon-type`) |
| match_results | POST `.../match_results` (live) | `create_match_results` (score, players, gameplay triggers, mode) | same as accomplishments |
| unlocked | GET `.../unlocked` | none | `0x006DEA70`: `item_list-summary.item` (`.guid`) |

Media and replay upload addresses also exist (`0x0072F680`–`0x0073B8C0`,
`personas/<p>/sku/<sku>/media...`); not examined.

## Over Blaze

Component **0x081D** (name switch near `0x01095DD0`): 1 purchaseGameWin,
2 purchaseGameDraw, 3 purchaseGameLoss, 4 purchaseGameMatch, request
`PurchaseGameRequest` {`MID`, `MTYP` USER/CLUB}. Errors: `0x1081D` general,
`0x2081D` database, `0x3081D` invalid parameters. Not seen live.

## The overlay

The Football Club overlay is a separate game module,
`dlc/dlc_powdll/dlc/powdll/powdllzf.dll` ("POW": `FIFA_POW_NUCLEUS_PROXY_URL`,
`Events.POW.*`). Not analysed.

## What the server answers

`configuration`, `full`, `summary`, `event`, `match_results`,
`accomplishments`, `unlocked`, `buddies`, `online_stats`, `bio`. It offers no
triggers, accomplishments or items, and awards no credits. The presence poll is
set to 300–600 (units assumed seconds). Still 404: `profile_page`,
`playerhub`, `onlineStatus`, the buddy list, and `/content/tutorials`.

## Why it says "Not Connected" (2026-12-03)

The overlay (`powdllzf.dll`, code not encrypted on disk) is a second web
service with its own login, and the server gives it no address:

- Config keys read at `0x10032C00`: `FIFA_POW_URL`,
  `FIFA_POW_CONTENT_SERVER_URL`, `FIFA_POW_NUCLEUS_PROXY_URL`,
  `FIFA_POW_MMM_URI`; `POW_IS_ON` at `0x10033017`. Which config section they
  come from is not traced. None is sent today.
- Login `pow/auth` (`0x100357DD`), body built at `0x10033700`:
  `nucleusPersonaId`, `nucleusPersonaDisplayName`, `locale`, `method` (`cas`),
  `priorityLevel`, `identification{EASW-Session, EASW-Token}`. The reply gives
  a `sid` (`0x1001E728`), sent back as `X-POW-SID`.
- Then: `pow/lvl/user/...`, `pow/bank/user/account`,
  `pow/bank/currency/pow_funds/cap/info`, `pow/store/catalog/`,
  `pow/store/game/fifa13/catalog/list`, `pow/inventory/item[/list]`,
  `pow/news/...`, `pow/chal/user/prog`, `pow/pfyc/...`, `pow/lb/game/...`.
  Their reply parsers are not traced.

## Presence interval is in milliseconds (2026-12-03, live)

`nextPresenceEventUpdateBestAfter` / `BestBefore` of 300 / 600 made the game
post presence 1413 times in 884 s. Now 300000 / 600000.
