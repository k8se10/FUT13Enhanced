# Patch Notes

## Unreleased — Pre-Alpha (2026-12-03) — Project setup and network recon

**Summary:** Project created. Found the EA endpoints FIFA 13 contacts, and added a listener that logs what the game sends when it tries to reach them.

### What's New
1. **Login completes.** With the UserAuthenticated notification, FIFA 13 finishes signing in to the local server and moves on to its post-login setup. See issue #1.
2. **Post-login replies.** postAuth, telemetry info, user settings that persist across sessions, account info, and menu text for server-provided strings. See issue #2.
3. **Saved Ultimate Team club (untested live).** Creating a club now saves it, with 22 bronze players, a manager, 500 coins and free FIFA Points, and answers the hub, squad, credits and pile calls that follow. Squad changes aren't saved yet. See issue #5.
4. **Football Club replies (untested live).** The game's Football Club calls, which all failed before, are now answered.
5. **Squad changes are saved (untested live).** Swaps, formation, captain, kick takers and squad name now persist, and the club search lists your players.
6. **Match coins and your record (untested live).** Finishing a match now pays coins and counts the win, draw or loss; leaving early pays nothing.
7. **Quick sell (untested live).** Selling a player removes it from your club and squad and adds its quick-sell value to your coins.
8. **The store (untested live).** Bronze, silver, gold and premium gold packs of 12 players, paid with coins or free FIFA Points; new players wait to be sent to your club.
9. **Pack odds.** Better players are now rarer in packs, a little more with each rating point, more so above 85 and again above 90. Before, every rare gold was equally likely.
10. **Special cards (untested live).** The server can add special versions of players from a list on your PC, and Gold and Premium Gold Packs now hold one occasionally (about 1 Premium Gold Pack in 50). The list itself is not part of the project.
11. **All the special cards (untested live).** A downloaded card spreadsheet can be turned into your special-card list: in-forms, Team of the Season, Man of the Match, Team of the Year and the record breaker. About 1 Premium Gold Pack in 10 now holds a special.
12. **More packs.** Premium Bronze, Premium Silver, and a Special Offers section: Silver Players Premium, Jumbo Premium Gold, Gold Players Premium, Mega and Jumbo Rare Players. All hold players only for now, and some prices and contents are this project's own.
13. **Harder pack odds.** From a Premium Gold Pack: an 86+ player about 1 in 9, 89+ about 1 in 100, 91+ about 1 in 800, a special card about 1 in 34.
14. **Single-player Seasons and cups (untested live).** Five divisions of ten games, and Bronze, Silver and Gold cups, against real clubs of matching strength.
15. **The transfer market works.** Search with the usual filters, bid, Buy Now, watch auctions, send cards to the trade pile, list them and sell them (5% tax). Other sellers and buyers are simulated by the server; only player cards are on sale so far.
16. **Seasons and cups count.** Season results add up over 10 games, with promotion, relegation, title coins and trophies; winning a cup final pays its prize.
17. **Special card mix (untested live).** The type of a special is now drawn first: in-forms 42%, Team of the Season 35%, Team of the Year 15%, Man of the Match 6%, record breaker 2%. Within a type, high ratings are much less buried than before. Team of the Year cards go from almost unseen to about 1 special in 7; in-forms and MOTMs are rarer. These shares are this project's own.
18. **Duplicates (untested live).** Packs can now give players you already have. The game is told they are duplicates, and moving one to your club is refused; quick sell it or send it to the trade pile. Before, the server silently left owned players out of packs, so duplicates never appeared.
19. **Test packs (untested live).** Two packs under Special Offers, shown only while `server/data/test_packs.txt` exists: **Every Player Card** (one card of each of the 19 designs) and **Staff And Club Items** (a manager, home and away kits, badge, stadium and ball). Purple, green, pink and teal use made-up stand-in cards, never found in normal packs or the market.
20. **The Team of the Week challenge has teams to play (untested live).** A made-up club, "OfficialK8 TOTW", appears among your friends' clubs, and the challenge reads its squads. The Team of the Week squad changes every 15 minutes and goes round all 46 weeks in your special-card list. Its name carries the time left when the screen asked (it does not tick while you look at it). Team of the Year and Team of the Season squads sit in the other tabs.
21. **Winning the challenge pays a one-off prize for each 15-minute turn (untested live):** 150 to 1,000 coins by difficulty.
22. **Run `python -I tools/import_specials.py <your spreadsheet zip>` again to get the weeks.** Without it there is no challenge club. (Already done on this PC.)
23. **FUT13Enhanced loader: a `dinput8.dll` that goes beside `fifa13.exe` (untested in game).** It changes the game's error messages to our own and shows "OfficialK8 servers" wherever the game names EA's servers or Origin. It changes only the text the running game holds: no game file is edited and none of the game's code is patched. It writes `fut13enhanced.log` beside the exe. To remove it, delete `dinput8.dll`. English (US) only.
24. **Contract, fitness, healing and team talk cards (untested live).** They come in packs, appear in your consumables, can be applied to a player or manager, and can be quick sold. They can't be traded yet.
25. **Matches now cost something (untested live).** Each finished match uses one contract for your starting eleven and manager, and keeps the fitness, morale and injuries the game reports. New cards start with 7 contracts, so you'll need contract cards from packs after a few matches.
26. **FIFA 13's real packs (untested live).** The store now has 29 packs with the game's own ids, sizes and rare counts: standard, premium and jumbo packs, player-only packs, contracts and consumables packs, the two once-only upgrade packs, Rare Gold, Mega and the rare player packs. This replaces the earlier made-up half-and-half split.
27. **Mixed packs hold everything:** players, consumables, managers, coaches, physios, kits, badges, stadiums and balls, slot by slot (about 35% players, 45% consumables, 5% staff, 15% club items; an estimate, not EA's odds).
28. **New gold rating odds.** Gold players are now drawn by rating band. Top players are more common than before: a Premium Gold Pack holds a 90+ about 1 time in 70 and an 85+ about 1 in 14.
29. **Only players can go to the trade pile for now.** Staff, club items and consumables stay where they are (the game will say the pile is full) instead of disappearing from view. The consumables pile holds 50.
30. **Ball Points replace FIFA Points (untested in game).** Nothing is sold. A new club starts with 2,500 once the introduction is done, 200 more arrive each day (midnight UTC; missed days don't add up), and each match won adds 20. Every pack has a price in coins and in Ball Points at FUT 13's rate of 50 coins to a point, so a Gold Pack is 100. The FUT13Enhanced loader renames FIFA Points in the game's text and hands the store your balance (memory only). The FIFA Points icon is tinted blue as the game draws it; the "FIFA POINTS" banner picture is unchanged.
31. **A Ball Points introduction (untested in game).** The first time you reach the Ultimate Team hub, after finishing or skipping the introduction, a popup explains Ball Points. It shows once per club.
32. **The project is named FUT13Enhanced.** In-game messages and documents use that name; single player is its current stage, not part of the name. The loader's log is now `fut13enhanced.log` beside the game.
33. **More Ball Points.** A new club starts with 5,000 (was 2,500), 500 arrive each day (was 200) and a won match adds 50 (was 20). Pack prices are unchanged.
34. **One DLL, nothing to start (untested in game).** The server now runs inside the game, in `dinput8.dll`, and the game's lookups of EA's servers are answered from your own PC: no server window, no hosts file and no administrator rights. Your club, settings, special-card list and logs are in `%APPDATA%\FUT13Enhanced`; to keep an earlier club, copy the files from `server\data` there. The club file is now written so that a game crash can't cut it short. See issue #11.
35. **Training, position and formation cards (untested live).** Training boosts a player until his next match; position cards move him (for example CM to CAM); formation cards change a player's or a manager's formation. They come in consumables and mixed packs and can be applied from your club.
36. **Staff bonuses (untested live).** Your manager and the coaches and physios you own now add to what contract, fitness, team talk and healing cards give, and the game is told the percentages. The manager's 5 per cent a level and the 50 per cent cap are this project's own figures.
37. **Making a badge, kit, stadium or ball active (untested live).** The ones your club began with are listed with the rest, so you can switch back.
38. **Staff, club items and consumables on the transfer market (untested live).** They can be searched, bought, listed and sold like players. This replaces entries 24 and 29. Prices are this project's own.
39. **The "Staff And Club Items" test pack holds more:** the four kinds of coach and one of each consumable, up to 20 cards.
40. **Market prices follow FUT 13's buyers (untested live).** Pace, the English and Spanish leagues, Brazilians and a few famous names now cost more: quick silvers go for thousands (Agbonlahor around 144,000), and CAM to CM, CF to ST and 4-1-2-1-2 cards are dear. This also changes what your own listings sell for. Figures are fitted to fan guides of the time, partly estimated.
41. **The market learns from your trades (untested live).** Buying a card nudges its price up, and a little for similar cards (same league, nation, rating, role and pace); selling cheaply or listings that end unsold nudge it down. One trade moves a price a few per cent, from the next hour, and the change fades by half each week. A learned price stays between half and double the researched one. The simulated market's own trades don't count. What it has learned is kept in `%APPDATA%\FUT13Enhanced\data\market_model.txt`; delete the file to start over.

### Fixed
1. **Menus showing raw `SDB_*` ids.** The server now supplies text for server-side menu strings, with a readable fallback for any id it doesn't know. See issue #2.
2. **Post-login crash (likely fix).** Cross-checking the game's three crash dumps traced the crash to FIFA's OSDKSettings component. The server sent no settings groups, so a lookup of the `O_SG_TCKR` group returned null. The server now provides all six settings groups. **Not yet confirmed live.** See issue #2.
3. **Second post-login crash (likely fix).** The next crash (`0x0069EBA0`) was the `O_SG_USER` → `UACCT` view lookup returning null. Settings groups now carry every view and setting the game uses. Friends/preferred/avoid lists and stats period ids are populated too. **Not yet confirmed live.** See issue #2.
4. **Third post-login crash (likely fix).** The next crash (`0x0069EBAE`) was a setting lookup returning null: the game resolves settings by id from `fetchSettings` and each group's setting list, and both were empty. The server now defines all 89 of the game's settings and lists them in every group and view. **Not yet confirmed live.** See issue #2.
5. **Fourth post-login crash (likely fix).** The game defines 22 matchmaking settings itself, and our settings reply overwrote them (crash at `0x010A13D1`). The server now sends only the settings the server owns. **Not yet confirmed live.** See issue #2.
6. **Fifth post-login crash (likely fix).** `O_FWD_EMAIL` (and `O_EGstat`) are text settings, but the server sent them as numbers, so the game read past the object (crash at `0x0063591A`). They're now sent as text settings. **Not yet confirmed live.** See issue #2.
7. **Sixth post-login crash (likely fix).** Sending every settings view in every group used up the game's fixed pool of 32 views (crash at `0x0066F3B9`). Groups now carry only their real views (`UACCT`, `UGEN`, `ULCKR`), and the groups reply shrank from 126 KB to 6.5 KB. **Not yet confirmed live.** See issue #2.
8. **No online content owned.** The server answered the entitlement check with an empty list, so the game saw no online access or content. It now grants `ONLINE_ACCESS` plus the FUT, EAS and adidas content tags, in the form FIFA 13's own check accepts. **Not yet confirmed live.** See issue #3.
9. **FUT config download had no server address.** FUT downloads a boot config file (`futBoot.xml`) before opening. Its address comes from the server config (`FUTBOOTCFGFILE_URL`), which we never sent, so the download failed at once and FUT reported "servers unavailable". The server now sends that address, and its new HTTP responder serves the file with values that pass the game's checks. **Not yet confirmed live.** (An earlier attempt pointed the EA SPORTS World URLs at this machine; that wasn't the path FUT uses.) See issue #3 round 3.
10. **Unsaved user settings.** Settings that were never saved now return the real "record not found" error instead of an empty reply. This did not fix the post-login crash; that's fix 2 above. See issue #2.
11. **FUT "error connecting" after the entry check.** FUT signs in to its web service with an EA SPORTS World session. The game never started that sign-in, because its allowed-locale list defaulted to one that matches no locale. The server now allows every locale, answers the EA SPORTS World sign-in, and points FUT's web service at this machine. The EA SPORTS World sign-in now works (confirmed live), and FUT's web login (`ut/auth`) is answered with a session id and server time. **FUT entry not yet confirmed live.** See issue #3 rounds 4–6.
12. **Captain pack empty, then a crash.** The game expects three packs per captain, numbered 0-14; it got five numbered 1-5. Each captain now has three squads and the game picks one at random (**not yet confirmed live**, round 14).
13. **Every auction player shown as a striker.** The intro's practice auction now offers ten real strikers, and you get a matching home and away kit (round 15).
14. **Crash when facing the charity match opponent.** The previous fix left a striker space empty in every squad, including your opponent's. All squads are full again; the game clears your striker space itself (**not yet confirmed live**, round 16).
15. **Online Seasons timeout (likely fix).** The server never sent the season stats the game was waiting for. It now sends them, answers the two club lookups and provides ten divisions of season rules. **Not yet confirmed live.** See issue #6.
16. **Unanswered Blaze requests (untested live).** Friend lookup, inbox, stat group list, key scopes and the calls that only report data now get proper replies.
17. **Online Seasons division counts (likely second fix).** Seasons also asks how many players are in each division, which was still unanswered and would have timed out the same way. See issue #6.
18. **Error right after creating your Ultimate Team club (untested live).** The game asks for the club's staff bonuses and the server had no answer; it now has one, plus the My Club statistics.
19. **Error on entering Ultimate Team with a club (untested live).** The server now answers the two requests the game makes on entry that it was missing: your user data and whether a store purchase is waiting.
20. **Naming your club failed (untested live).** The server now saves the new name and abbreviation.
21. **Error after naming your club (untested live).** The game asks for unassigned cards at `purchased/items`, not the path the server had; the same fix covers opening a store pack. Team of the Week data is now kept too.
22. **Hub requests with no answer (untested live).** The event feed, your friends' club info and an empty transfer market search are answered.
23. **Store stuck on "updating catalogue" (untested live).** The game's store engine was asking EA's Origin about real-money products and gave up when nothing answered. The server now gives it your own copy of the store list with those products removed, read from your install; FIFA Points stay free.
24. **Crash on opening the store (untested live).** The game was told to download pack pictures, got none, and crashed trying to draw an empty one. It's now told to use its own artwork, and any picture it still asks for gets a plain placeholder.
25. **FIFA Points packs (untested live).** Every pack now costs 0 FIFA Points. The balance the store shows comes from Origin, so it still reads empty; the game's "add FIFA Points" option has nothing to open.
26. **Logged out after opening a pack (untested live).** The server now answers the new-card statistics and your leaderboard entry, which the game asks for after a pack and was told did not exist.
27. **Consumables shown as "FULL!" (untested live).** The server now sends a size for the consumables pile.
28. **Making a new squad threw you out of Ultimate Team.** You can now keep up to 15 squads, switch between them and delete them. Not tested live yet.
29. **The game was reporting to Football Club about twice a second.** It now does so every five to ten minutes.
30. **Your club was reported as being in Division 10.** FUT 13 has five divisions; a new club starts in Division 5.
31. **The game froze when opening single-player Seasons.** One field in the new season list was something the game can't read.
32. **The game crashed after opening a single-player Season.** The server told it about a saved season that didn't exist.
33. **A club that opened more than about 80 packs would have broken.** New players' ids would have run into the manager's and the club items'.
34. **The game crashed when you selected a player on the transfer market.**
35. **The Transfer Market tile showed 0 live auctions.** It now shows how many are running.
36. **Seasons still crashed, and the Tournaments screen was given the wrong reply.** Online seasons now report a failure; online play is not offered.
37. **"Not found" on special packs (untested live).** The four biggest Special Offers packs asked for artwork level 5 or 6; the game only has the player picture on a pack for levels 1 to 4. They now use level 4.
38. **Bought players couldn't be collected ("trade list full").** After a Buy Now the game moves the card to your new items; the server didn't know that move, refused it, and reported the refusal as a full trade list. Your purchases made before this fix are still saved.
39. **Player searches in your club ignored every filter (untested live).** Position, level, nation, league and club now apply, for example when picking a striker for a squad.
40. **Club player searches listed cards in the order you got them (untested live).** They are now highest rating first.
41. **The FUT13Enhanced loader never changed any text in the game (fix untested in game).** It rejected the game's own copy of the text because a few padding bytes after the last string differ from the file. It now compares up to the last string. The new DLL has to be copied beside `fifa13.exe` with the game closed.
42. **Viewing a duplicate next to your own copy failed (untested live).** The game's request for particular cards was not answered.
43. **Deleting your club now removes everything it did,** including the record that you picked a captain and played the charity match, so a new club starts from the beginning. A copy is set aside in `server/data/fut_club.deleted-<time>/` and is never read by the game. The data the game saves just after deleting is also accepted instead of failing.
44. **The server runs from any folder.** Its log and settings paths were fixed to one PC's folder; they now follow the source tree.
45. **The game still said "FIFA Points" (fix untested in game).** The game loads its text again after starting, and the loader had only changed the first copy, so all of its wording was lost, including the Ball Points introduction. It now keeps watching and changes each new copy.
46. **A new squad filled itself with your previous squad (untested in game).** It now starts empty.
47. **Squads were not being saved.** The game kept one card from its introduction squad in an empty place, and the server refused any save containing a card you don't own, so every squad change was thrown away. Such a place is now left empty and the rest is saved. Server warnings now reach the log.
48. **The Team of the Week preview shows the Team of the Week.** It showed the Season Best squad, because the game previews the squad with the highest id. The week's name no longer has a countdown, which changed the name the game looks the squad up by; it now says the minute of the hour it changes ("TOTW 38 to :15").
49. **Challenge squads line up properly.** Each week now takes whichever of the game's 17 formations suits its players, with everyone as near their own position as the squad allows, and starts the week's actual eleven instead of mixing in substitutes. Every one of them was in 4-4-2 before.
50. **A player bought with Buy Now shows up straight away.** The game goes to your new items for him, but the server had put him on the watch list, so there was nothing there and you had to claim him from the watch list. Cards won by bidding still wait on the watch list.
51. **Buying no longer stops working after many purchases in a day.** Cards already collected still counted against the watch list's size.
52. **Player records are kept.** A card's games played, goals, yellow and red cards were always zero. They are now added up from each match's report; matches played before this don't count.
53. **Pressing on a card in the Transfer List does something (untested live).** A card sent to the trade pile and never listed was marked in a way the game reads as a cancelled auction, so pressing it did nothing and listing was impossible from that screen. It now has no auction state, and the price panel should open.
54. **The Pro Clubs settings request is answered (untested live).** It was the one request still unhandled in the logs.
55. **A card-for-card trade offer is refused properly.** It would have been answered as a missing page. Offering cards is still not supported.

### Investigated, Not Yet Resolved
1. **"Servers unavailable" for FUT, EAS and the MOTD.** The game now gets through online setup with no crash and stays connected. FUT, EA SPORTS Football Club and the main-menu news report their services as unavailable. Tracked in issue #3.
2. **"EAS FC Not Connected".** The Football Club overlay is a separate online service with its own login, which the server doesn't provide yet.
3. **Match types show errors.** Tournaments and offline Seasons ask the server for lists it doesn't provide yet.
4. **Leaderboards, trophy art and tutorial pictures.** The Ultimate Team leaderboards still show an error: they rank you against other players, so they wait with the online features. Trophy pictures and the hub's tutorial pictures are requested and not served; the game carries on without them.

### Groundwork
1. **Endpoint survey.** Static string scan of `fifa13.exe` found the Blaze redirector (`gosredirector.ea.com`), the HTTPS redirector (`gosca.ea.com:44125`) and `peach.online.ea.com`. See `CLAUDE.md` §1.
2. **Recon listener.** `server/listener.py` listens on 42127/44125/80/443 and hex-dumps all incoming traffic to `server/logs/`.
3. **Hosts redirect.** EA endpoints point at `127.0.0.1` through a marked block in the Windows hosts file. `tools/hosts_redirect.ps1 -Action add|remove` (run elevated) adds or undoes it, and the original is backed up to `backups/hosts.orig`.
4. **Redirector transport identified.** The first live capture shows the game opening `gosredirector.ea.com:42127` with an SSLv3 handshake (RC4/AES cipher suites). Its embedded trusted CAs are EA's OTG3 and GOS 2011, the same as ME3/BF3. See issue #1.
5. **SSL probe.** `tools/ssl_probe` (Rust, built on `blaze-ssl-async`) tests whether that crate's certificate gets past FIFA 13's certificate check, and logs the decrypted Blaze traffic.
6. **Listener port override.** `server/listener.py` takes ports as arguments, so it can run beside the probe.
7. **SSL check passed.** Confirmed live: FIFA 13 accepts `blaze-ssl-async`'s certificate. The SSLv3 handshake completes, and the first decrypted request (`Redirector::getServerInstance`) was captured. See issue #1.
8. **Blaze server.** `server/blaze` (Rust) has a redirector on 42127 that points the game at a main Blaze server on 10041, a TDF codec tested against the real capture, and full decoded logging. Unknown commands get an empty reply and are logged, so the login sequence can be mapped step by step.
9. **Login replies.** Real replies for preAuth, ping, fetchClientConfig, login, createPersona and loginPersona. One local account and persona (`FUT13Player`), plus UserSessions notifications after persona login. A test checks that every reply decodes cleanly. See issue #1.
10. **RE tooling.** `tools/re/`: a tag scanner, a PE dump helper, a TDF member-table extractor (1073 classes), and a stall-time memory dumper for offline analysis. Plus `tools/udp_listener.py` for QoS probes. See issue #1.
11. **Memory-dump RE.** `tools/re/mdmp.py` (minidump reader), `classmap.py` (all 871 TDF class names mapped to their exact fields, from the decrypted in-memory image) and `disasm.py` (capstone). See issue #1.
12. **UserAuthenticated notification.** The server now sends UserSessions notification 8 with the exact `UserSessionLoginInfo` fields after persona login. The id was confirmed from the game's code. PersonaDetails fields corrected.
13. **Name-switch extractor.** `tools/re/switchnames.py` pulls every command/notification/enum name switch (112) from the decrypted image into `tools/re/switches.txt`.
14. **Crash dumps.** `tools/wer_localdumps.ps1 -Action enable|disable` (elevated) makes Windows write a full dump to `dumps/crash/` when `fifa13.exe` crashes.
15. **Crash dump analysis.** `tools/re/mdmp.py` reads exception, thread and stack streams. The game's own `FIFACrashDump_*.dmp` files were analysed and cross-checked: same fault, registers and call stack in all three.
16. **Config audit tooling.** `tools/re/configdefaults.py` lists the config/option keys the game reads with their built-in defaults. Config reads always carry a default, so empty config maps can't crash the game. See issue #2 round 5.
17. **HTTP responder.** The Blaze server also listens on port 80 for files the game downloads by URL. It logs every request in full and answers unknown paths with a logged 404. See issue #3.
18. **FUT DLL analysis helper.** `tools/re/cards.py` maps the installed FUT DLL (`CardsDLLzf.dll`) for string-reference and disassembly lookups. See issue #3 round 4.
19. **HTTP requests from FUT hung for 30 s.** FUT's HTTP client ends its headers in a slightly non-standard way, and the server waited for more data until the game gave up. The server now accepts that form, and answers FUT's trusted-device and security-question checks (any answer is accepted), plus FUT's game settings (trade pile size, timeouts). See issue #3 rounds 6–8. The server now also tells FUT that no club exists yet, which should lead to club creation (confirmed live: FUT now takes the new-player path). It also answers the FUT 12 history and match-reset calls (confirmed live: FUT now gets in). It also answers the check for completed intro steps (**not yet confirmed live**, round 11). The first-run captain choice now has its five starter packs, built from the card database in your own install (confirmed live: the packs load). Picking a captain no longer fails for lack of the intro's text file, and your captain choice is saved (**not yet confirmed live**, round 13).
20. **Request body and parser walkers.** `tools/re/futbody.py` lists every JSON body the FUT module can send; `futwalk.py` walks a reply parser's nested fields.
21. **Screen function lister.** `tools/re/futscreens.py` reads the player's own screen files and prints function names only.
22. **Career and import listers.** `tools/re/careerlua.py` lists the career's native Lua functions from the memory image. `tools/re/loctext.py` decodes the game's own text from `locale.big`, as the loader does. `tools/re/iat.py` names the exe's imports.
23. **Static index of the game.** `tools/re/staticdb.py` writes a searchable disassembly of the whole game, with every function's calls, callers, strings and constants, to `dumps/static/` (kept out of the repository).

### Documentation
1. **No-empty-replies rule.** `CLAUDE.md` §6: every known command gets a fully populated reply, because the client doesn't null-check server data.
2. **Project rules.** `CLAUDE.md`/`AGENTS.md` (mirrored), this file, and `re_notes/known_issues.md`.
3. **Blaze protocol record.** `re_notes/blaze_protocol.md`: packet header, TDF format and captured requests, each marked confirmed or assumed.
4. **TDF member tables.** `re_notes/tdf_member_tables.md`: the on-disk member-table format, the type ids, and the classes identified so far.
5. **Known-issues index.** Issue #2 is marked Resolved and issue #3 was added to the index table.
6. **FIFA 09 Ultimate Team on the roadmap.** Added as issue #4 (roadmap idea, not started). The original mode was PS3 and Xbox 360 only.
7. **FUT club data requirements.** Added as issue #5: coins, stats, free FIFA Points and the full card set, including TOTY and specials.
8. **Card database access.** `CLAUDE.md`/`AGENTS.md`: the server reads card data from the player's install at runtime and copies none of it.
9. **FUT web API reference.** `re_notes/fut_web_api.md`: every FUT call and reply shape, generated from the game's code.
10. **FUT client reference.** `re_notes/fut_client.md`: request addresses and bodies, accepted card values, match reward fields and the card database's rule tables.
11. **FUT client reference, extended.** Error replies by HTTP status, downloaded content paths, purchase states, and trade pile size (pile key 2) confirmed from the code.
12. **FUT screen map.** Which game functions each FUT screen uses, in `re_notes/fut_client.md`.
13. **FUT 13 game design research.** `re_notes/fut13_game_design.md`: how the original mode worked, from web sources, each point marked confirmed, single source or unverified.
14. **Online Seasons protocol.** The season stats, rules and notification, added to `re_notes/blaze_protocol.md`.
15. **More Blaze commands.** UserSessions, CensusData, Rooms, Mail and GameReporting command names and what each reply needs, in `re_notes/blaze_protocol.md`.
16. **EA SPORTS Football Club protocol.** `re_notes/easfc.md`: every web call, what each reply must hold, and the Blaze purchase commands.
17. **Store findings.** Pack states, sale types, categories, the description file layout and the buy, move and quick-sell replies, in `re_notes/fut_client.md`.
18. **Architecture notes.** The new server modules and saved files, in `CLAUDE.md` and `AGENTS.md`.
19. **Special cards.** FUT's card database holds only base cards, so special versions must be made by the server. In `re_notes/fut_client.md`.
20. **Removed the rule against restarting the server under a running game.** It rested on the disproved theory.
21. **Correction: pack artwork.** An earlier change meant to stop the store asking the server for pack artwork did the opposite: it asked for it.
22. The store opening, and buying a pack with FIFA Points, are confirmed in the game; earlier entries marked them untested.
23. The game no longer left Ultimate Team after the new-card and leaderboard replies were added; the entry above marked that untested.
24. **Bot players' matches.** The plan now says bots play matches with the game's AI in control, at a weighted random difficulty.
25. **Name and install plan.** The mod is FUT13Enhanced (single player for now), to be installed by dropping it beside the game.
26. **How the game holds its text, and how the loader changes it, is in `re_notes/loader.md`.**
27. **CLAUDE.md and AGENTS.md showed the loader build command garbled.** It is `loader\build.cmd`.
28. **FUT 13 pack catalogue added** (`re_notes/fut13_packs.md`), with what the game's own text confirms and the odds measured on a real card database.
29. **Public repository layout.** Added a README, license, contributing guide, code standards, security policy, code of conduct, issue and pull request templates and a build check on GitHub.
30. **Training, position and formation cards, staff bonuses and card activation are recorded in `re_notes/fut_client.md`,** with what the leaderboard and trophy requests expect.
31. **How market prices were chosen is in `re_notes/fut13_prices.md`,** with the guides used.
32. **Career mode notes extended** (`re_notes/career_mode.md`). They now cover how the career's Lua is loaded and run (41 scripts joined into one buffer), how its functions are registered, how config files are read, and the awards career already gives (Team of the Week, Best Team of the Competition, Player of the Month and others). They also say where the loader could add Lua and native functions without changing a game file.
33. **Career Lua API reference** (`re_notes/career_lua_api.md`): all 394 native functions career scripts can call, with argument counts and how many shipped scripts use each.
34. **FUCM design recorded** in `re_notes/career_mode.md` §14: FIFA Ultimate Career Mode, the planned Ultimate Team and Career Mode hybrid (cards in the lineup, temporary special cards from career awards, chemistry that grows with matches played).
35. **README and known issues updated.** The README lists the newer Ultimate Team features (training, position and formation cards, staff, club items on the market, learned prices) and adds FUCM to the roadmap. FUCM is known issue #14.
36. **How career reads and writes its database is recorded** (`re_notes/career_mode.md` §3.3): a query layer named FCEData, with SELECT and UPDATE seen, for example the team budget update. FUCM's permanent stat rises could use it.
37. **Career's in-match attribute modifiers are recorded** (`re_notes/career_mode.md` §5.10): captain, form, press conference and away effects, the 33 attributes they change, the limit on each change, and the match engine's own modifier types, chemistry among them. FUCM's special cards and chemistry are the same kind of change.
38. **The README now says plainly that FUT13Enhanced does not provide special-card data.** Players get it themselves (an archive of FUT 13 card data, or their own game); without it the game runs with ordinary cards only.
39. **Where a match gets each player's attributes is recorded** (`re_notes/career_mode.md` §5.10): the match build asks the game mode for the 33 attributes of every player, and any answer above 0 replaces the value. This is where FUCM's special cards can change a player for one match without changing the database.
40. **README roadmap: FUCM set out in full.** Cards, special cards and which awards give them, long-term growth, chemistry, CPU clubs, training, coaches and youth, and what the career research has found so far.
41. **README roadmap: bot players described correctly.** They no longer read as playing "on the same terms as you": bots earn coins from matches and the market like any player, but never get anything free, and pay coins for every pack.
42. **How chemistry changes a player in a match is recorded** (`re_notes/career_mode.md` §5.10): each player's chemistry (0–100) is averaged with his morale into one factor, and each of the 33 attributes moves along its own tuning curve. Who sets a player's chemistry before a normal match is still being traced.
