# FIFA 13 Career Mode (Manager and Player): static record

Date: 2026-12-05. Static analysis only: the player's own install (read-only), the decrypted memory image of `fifa13.exe`, the shipped database meta, and server logs. Nothing here was tested in a running career.

**Markers.** *Established* means read directly from a file, table, column or address. *Inferred* means deduced from names, layout or values and not confirmed by running the game. Statements without a marker are established. Addresses are virtual addresses in `fifa13.exe` (image base `0x400000`).

## 1. Where things live

| What | Location |
|---|---|
| Career game logic | `fifa13.exe`, namespace `FCEGameModes::FCECareerMode` |
| Competition engine (fixtures, standings, scheduling, advancement, match sim) | `dlc/dlc_FootballCompEng/dlc/FootballCompEng/FootballCompEngzf.dll` |
| Tuning files, competition data, Lua scripts | `data1.big`, under `dlc/dlc_footballcompeng/dlc/footballcompeng/data/` |
| Career screens | `data1.big`, `data/ui/game/screens/career/*.big`; `data0.big`, `data/ui/game/main/careermodemain.big` |
| Screen art | `data/ui/artassets/cm*` |
| Database and its schema | `data0.big`, `data/db/` (`fifa_ng_db.db`, `fifa_ng_db-meta.xml`) |
| One Lua override | `patch.big`, `scripts/playervsformerteam.lua` (no textual difference seen from the base copy) |
| Soak-test switches | `data7.big`, `testdata/testini/test_autosmoke_careermode.ini` |

**Engine DLL.** 856,576 bytes, not encrypted on disk, preferred base `0x10000000`, exports `PlugInitialize_` and `PlugDeinitialize_`, imports only MSVCR100 and KERNEL32. Class names include AdvancementManager, CompetitionObjectManager, SchedulingManager (with a "real world" behaviour that reads `compdata/schedules` and a "planned" behaviour that generates dates), and Standings, Statistics, Sim, Script, Debug and Data managers. Sim results carry goal, card, injury, substitution and missed-penalty incidents. It was not loaded in any of the existing memory dumps.

**Screens.** The packages cover calendar, contract, job offers (club and international), manager preferences, career type, player type, pro selection, team selection, mailbox, press conference, stadium upgrade, squad ranking, pre-match report, hubs, season and match objectives, squad, stats, transfers, youth scouting (country list, scout hire, scout network, youth squad, region maps `z0` to `z8`), the first European season and internationals. Their Apt ActionScript is mostly view code that talks to `ION_CareerMode` and `GameServices`. The data and rules are pushed in by native screen controllers in the exe.

**Language.** The story, news, email, objective and event scripts are Lua (the exe carries Lua 5.1.3).

## 2. Code structure

**Managers** (class names in the exe): Achievement, ActionPopup, ActiveCompetitions, AttributeModifier, Awards, Board, Budget, Calendar, CommentatorNotes, ConcurrentMatch, ContractTermination, CreationZone, Email, EndOfSeason, EuropeSeasonOne, Events/MailBox, Finance, Fitness, Fixture, FriendlyMatch, InterestingResult, Internationals, JobOffer, JobSwitch, Loans, MainHub, ManagerAI, ManagerHistory, ManagerSuccess, MatchImportance, MatchSimulator, MediaSponsor, News (world, transfer, international, club, breaking), PersistentEvents, PlayAsPlayer, PlayerContract, PlayerForm, PlayerGrowth, PlayerMonitoring, PlayerMorale, PlayerRetirement, PlayerSearch, PlayerStatus, PlayerValue, PlayerWage, Radio, PAPMatchObjective, PAPSeasonObjective, ManagerModeSeasonObjective, SaveLoad, Scout, Script, SeasonObjective, SeasonSituation, SeasonStats, SimDay, SquadRanking, Story, Suspension, TalkToPress, Telemetry, Transfer (acceptance, activity, listing), Trophy, Unlockables, User, YouthPlayer. "PAP" is Play As Player, the Player Career.

**State machines** (names around `0x2FEB060`-`0x2FEB470`):
- New career: PrepareSquadsForMode, CreationZoneSetup, ActivateCompetitions, InitInternationals, InitTeamRatings, SelectJob, GetSeasonInfo, AdvanceToDate, DoSeasonOneWork, Complete.
- Job selection: SetActiveTeams, RankSquad, InitPlayerContracts, GetTransferDates, SeasonStart.
- Season start: GetPrimaryComp, GetDomesticSeasonDates, ScheduleFriendlies, PlayersRetirement, InitPlayerGrowth.
- Season end: UpdateUserPlayerContracts, RenewCPUPlayerContracts.
- Separate machines for switching jobs.

**Career types.** Manager and Player careers exist. The exe also has `_PlayerManager` labels (`FLB_CareerType_*` at `0x2FB7CE0`-`0x2FB7D18`, in a pointer table beside leaderboard labels; save and autosave display names near `0x2FB26CC`). Whether a combined player-manager career can be started or reached in FIFA 13 is **not established**: the career type screen takes its list of options from native code, and public coverage disagrees. Do not assume it exists.

**Debug menus.** Strings near `0x2FF6718` and `0x3008064` name load/new career, autosave load, debug teams, sim engine, send scout mission, morale log and player edit menus. Whether they can be reached in the retail build is unknown.

## 3. Database

The meta XML gives each table a `savegroups` attribute and insert/update/delete caps, and each field a type, range and key flag. `tools/re/t3db.py` reads it.

### 3.1 Save groups

| Group | Tables |
|---|---|
| `careermode` (45) | `career_*` state, plus `fce_` settings, scriptfunctions, stageadvance, advancement, standings, scheduleinfo, competitioninfo, competitionteams, compavgs, weathersettings, activeteams |
| `common_tournament` | `fce_fixtures`, `fce_statistics` |
| `squads` (with `players`, `onlsquads`, `formupdate`) | teams, players, team-player links, leagues, formations, manager, stories, experiencepoints, playerloans, createplayer, player_career, player form/grudge tables and similar |
| none (static) | `player_stats` schema, name lists, regen and youth attribute tables, bonus tables |

The array of group names is at `0x3CA4978` (careermode, common_tournament, squads, onlsquads, formupdate, tempsquads, eatrax, temparenaplayer, customformations, customteamstyles, assets). `SaveType_Career` is registered near `0x9F517B`. *Inferred:* a career save holds the careermode, common_tournament and squads groups.

In the shipped database the `career_*` tables are mostly empty. The populated ones are board outcomes (per league), calendar (one placeholder row), manager preferences (one row), fixture info, league balls, name lists, news picture weights, player bonus percentages, and the regen and youth attribute tables.

### 3.2 Key tables and columns

Table capacity (rows) is in parentheses.

**Users and manager**
- `career_users` (64): userid, usertype, playertype, seasoncount (0..15), firstname, surname, clubteamid, nationalteamid, leagueid, wage, primarycompobjid, sponsorid, nationalityid, agentname.
- `career_managerinfo` (8): boardconfidence (0..100), managerreputation (0..1501), seasonobjective1-3 and their results, wage, totalearnings, clubteamid, internationalteamid, losingstreak, playersreleasedthisseason, biggest win and loss.
- `career_managerpref`: transferbudget, wagebudget, start-of-season budgets and wage bill, boardfinancialstrictness (0..3), boardaidifficulty, matchdifficulty (0..5), halflength, currency (0..2), bonuspercentage, stadiumid, playasaiteam.
- `career_managerhistory` (45): per season results, goals, points, league position, league, cup and Europe objective and outcome, trophies, biggest buy and sale.
- `career_managerawards`, `career_trophies`, `career_competitionprogress`, `career_clinchedobjectives`.

**Calendar**
- `career_calendar` (1): startdate, enddate, currdate, setupdate (as yyyymmdd), two transfer windows as month-day. The shipped row has windows 7/1-8/31 and 1/1-1/31.

**Transfers and contracts**
- `career_transferoffer` (2000): offerid, playerid, teamid, offerteamid, offeredfee, desiredFee, valuation, offeredwage, offeredbonus, offeredcontracttype, squadrole, counteroffers (0..7), stage (0..5), result, approachreason, isloan, isloanbuy, isCPUTransfer, issnipe, snipedteamid, exchangeplayerid, transferwindow, date, startdate.
- `career_transferlist` (15000), `career_loanbuy` (70: playerid, future_fee, stage), `career_blacklist` (400).
- `career_playercontract` (73): wage, salary_demand, offered_wage (max 1,000,000), bonus, contract_status (0..8), negotiation_status (-1..10), extension_years, negotiation and status-change dates.

**Youth and scouting**
- `career_youthplayers` (16): monthsinsquad (0..48), playertype (0..7), potentialvariance, swinglowpotential, playertier (0..3). `career_youthplayerhistory` (64).
- `career_scouts` (3): knowledge (0..4), experience (0..4), state, regionid (0..9), nationality, names.
- `career_scoutmission` (3): scoutid, nationality, playertype, durationid (0..2), returningdate.

**Player Career**
- `career_playasplayer` (8): playerid, position, playerrequest (0..3), requestactiondays, counts of transfer, loan and withdraw requests (0..5), lastwithdrawdate, consecutive club and nation matches benched, playedlastmatch.
- `career_playasplayerhistory` (75): per season appearances, goals, saves, passes, shots and tackles, man of the match, cards, overall, wage, value, club level, table position, trophies, ratings.
- `career_playermatchratinghistory` (630): playerid, date, rating, minutes.

**Growth**
- `career_growthcurveinfo` (350): physical, skill and mental curve ids (0..3) and offsets (-3..3).
- `career_playergrowthuserseason` (350): a full attribute snapshot per player. `career_playergrowthhistory` (15500), `career_playergrowthupdates` (70).

**Presentation and misc:** `career_news` (25 rows; title 128, body 2560 characters, importance, emotion, team and player ids), `career_newsban`, `career_playerawards`, `career_teamofweek`, `career_squadranking`, `career_persistent_events`.

**Base tables career depends on:** `players` (14845 plus 2415 spare rows; overall and potential 1..99, contractvaliduntil, birthdate, isretiring, internationalrep), `teams` (transferbudget 0..500,000,000, domestic and international prestige 0..20), `leagues` (37 plus 5 spare), `teamplayerlinks`, `playerloans`.

## 4. Competitions and calendar

`data/compdata/` describes the whole competition world as text:

- `compobj.txt` (`id,type,shortname,namekey,parent`): a tree of root, 7 confederations, 24 nations, 80 competitions, 348 stages and 1160 groups. Types are 0 to 5 in that order.
- `settings.txt` (`compobjid,key,value`): competition type, rules, match end rules and importance, schedule (season start month, friendlies), advancement, standings (points, sort order), prize money, qualification slots.
- `tasks.txt`: actions such as UpdateTable, UpdateLeagueTable, FillWithTeam, FillFromLeague, FillFromCompTable (with backups) and FillFromSpecialTeams.
- `initteams.txt`, `standings.txt`, `advancement.txt`, `schedule.txt`, `weather.txt`, `compids.txt`, `activeteams.txt`.
- `schedules/c<id>_s1_<year>.txt`: real fixture lists (date, time, home id, away id) for a few competitions.
- `compdata/fut/` is a separate set for Ultimate Team.

Engine capacities are the `fce_*` table sizes (standings 5000, fixtures 4000, schedule info 2000, competition info 2000, competition teams 500, active teams 64, and so on).

Defaults in `cmsettings.ini`: the calendar starts 1/1/2012. `RUN_FIRST_SEASON_CODE` enables first-season special handling, which removes the user's team from European competition in season 1. `data/euroseededteams.csv` lists the season-1 European groups. `internationals.txt` holds per-nation tiers and tournament objectives (column meaning *inferred*). The seasoncount range suggests a limit of 15 seasons (*inferred*).

## 5. Systems and the files that tune them

All paths are under the `data/` folder in section 1.

### 5.1 Core switches: `cmsettings.ini`
About 50 on/off toggles per subsystem in `[CAREERMODE_MANAGERS]`, with a separate `[TOURNAMENTMODE_MANAGERS]`. `[DEFAULTS]` sets squad size limits (18 to 42, at least 2 keepers, 7 on the bench), random seed, free-agent limits and script stripping. Other sections: logging, emails, fitness recovery, player regeneration, manager success and reputation, awards, budgets, finances, currency conversion, friendlies, match simulator, loans, stories, press, attribute modifiers, squad ranking, tiers, soak testing and unlockables.

### 5.2 Board, objectives and budgets
- `board.ini`: sacking on or off, confidence floor, points per result, when checks happen (after 15 games, then every 5), points per objective outcome.
- `seasonobjectives.ini`: checks per objective index for league, domestic cup and European cup, and Player Career completion thresholds.
- `managermodeseasonobjectivedata.csv` with `scripts/managermodeseasonobjectivemanager.lua`: league is the primary objective and cups are secondary.
- `cmsettings.ini` `[BUDGET]` and `[FINANCES]`: share of sale money returned by board strictness, transfer/wage split, league-result multipliers, per-league minimum and maximum budgets (keys by league id), extra-funds requests with a limit per window. Table `career_boardoutcomes` gives outcome bands per league.

### 5.3 Transfers, contracts, values and wages
- `transfer.ini`: CPU and user bid chances (user and Player Career differ), minimum players per position, superstar threshold, maximum counter offers, reply delay, relocation and nationality preference matrices.
- `transfers.ini`: deadline day, league buckets, loan and loan-to-buy lengths and fee reminders, offer timing, player and team decision points.
- `transferteamdecision.ini`: willingness to sell by time at club, squad size, rating and position.
- `playervalues.ini` and `playerwages.ini`: base value or wage by rating, modified by age, potential, contract, form, morale, prestige, international reputation and position.
- `playercontract.ini`: renewal odds by squad role, expiry warnings, renegotiation gap, re-signing fee, youth contract length.

### 5.4 Scouting and youth academy
- `scout.ini`: 3 scouts per user, a pool of 5 that refreshes weekly, hire cost by knowledge and experience, youth ages, potential tiers, a 16-place youth squad, promotion from age 16 with at least 3 months between promotions, youth retirement warnings.
- `youth_scout.ini`: 7 player types, their primary attributes and quality odds.
- Also `youthplayerattributes` in the database and the youth scout screens.

### 5.5 Growth, retirement and regeneration
- `playergrowth.ini`: experience-point growth. Match XP depends on minutes, substitute or reserve status, match type, importance, rating and opposition; Player Career has a multiplier; annual growth is capped by overall band; physical, skill and mental age curves; late-career decline.
- `agepercentagesxp.txt` (XP share by age), `ratingcurvetable.txt` (growth by match rating, for under, on and over curve), `matchposfactors.txt` (out-of-position XP factors), `playerattributetable.csv`, `playerrecoveryattributetable.csv`.
- `playerretirement.ini`: age window, a higher minimum for goalkeepers, odds by position group and age, batch size, back-filling of squads, target size of the young player population.
- `cmsettings.ini` `[PLAYER_REGEN]` plus table `regenplayerattributes`.
- `playerstoreplace.txt`: pairs of player ids for replacement.
- The exe names `player_growth.ini`, but no archive contains it.

### 5.6 Form, morale, fitness and selection
- `moralesettings.ini`: 0..100 scale and level bands, CPU default, team expectation and last result, playing time and squad role, wage and contract length satisfaction, team chemistry, end-of-season pull back toward the middle.
- `formsettings.ini` and `playerformratingmodifiertable.csv`: default form, number of recent matches weighed (user and CPU differ), extreme form, transfer effect.
- `fitness.ini`: 146 sections, mostly injury type by severity (recovery days and match-fitness time).
- `trainingevents.ini`: training injury odds by energy.
- `gpattributemodifiers.txt`: temporary in-match attribute changes (captain, form, press conference effects).
- `managerai.ini` (CPU line-up scoring), `matchimportance.ini`, `teamutils.ini` (squad role sizes, star rating).

### 5.7 Match simulation
`simsettings.ini` (scoring, cards, substitutions, injuries, fatigue, how strongly data affects results, which attributes weigh on each event, match ratings), `concurrent_match.ini`, and `[MATCH_SIMULATOR]` in `cmsettings.ini`.

### 5.8 Job offers and reputation
`joboffer.ini`: when offers arrive, success and confidence thresholds, random offers with an expiry, games before a CPU manager can be sacked, wage tables and league multipliers. `[MANAGER_SUCCESS]` and `[AWARDS]` in `cmsettings.ini` weigh league, cup and European success and give reputation points. International job offers have their own screens and emails; the international team is stored in `internationalteamid`. The exe also loads `managerreputation.ini`, which no archive contains.

### 5.9 Press, news, email, stories
Lua scripts plus `storyusageflags.csv`, `validcnoteshooks.csv`, `commentators_notes*.ini`, `[TALKTOPRESS]` and `[STORY]`.

## 6. Player Career

- Fifteen objective types, defined in `papseasonobjectivedata.csv` and `papmatchobjectivedata.csv`: appearances, create goals, goals, assists, chances created, pass percentage, shot conversion, clean sheets, goals conceded per game, average rating, key dribbles, successful crosses, tackle success, fouls, saves to goals conceded.
- `scripts/papseasonobjectivemanager.lua` and `papmatchobjectivemanager.lua` choose by position. The match objective always includes average rating.
- `playasplayer.ini`: chance the manager agrees to a transfer or loan request by number of requests, minimum benched games, a selection bias in the user's favour, feedback threshold.
- State is in `career_playasplayer`, its history table and `career_playermatchratinghistory`. Requests are limited by the counters there.
- Growth uses the same system with its own XP factor (5.5).

## 7. Lua scripts and the engine API

52 scripts hold 631 functions. `eventtriggers.lua` provides the entry points (about to start the mode, new season, job switch and change, main competition scheduled, pre-season complete and others). `storylinestuning.lua` holds story tuning values.

The scripts call 368 external names, and 367 of them appear as strings in the exe (the exception is one pre-season check). *Inferred:* these are the native functions registered for Lua. They include:

- Players: read overall, potential, attributes, wage, age; retire, injure, override contract, query by potential and age.
- Morale and board: modify player morale and board confidence.
- Transfers and money: create offers, force a transfer or a transfer listing, update a team budget, generate transfer activity.
- Content: start and query stories and story variables, create news, send and configure emails.
- Objectives and selection: add primary, secondary and match objectives, pick a team, override Player Career selection.
- Time: add days to the current date.

## 8. Save files

No career save exists on the machine examined. The container below was read from a settings save, so using it for career saves is *inferred*.

| Offset | Content |
|---|---|
| `0x00` | 16-byte type name (truncated `SaveType_...`) |
| `0x10` | zlib CRC-32 of bytes `0x2C` to the end (verified) |
| `0x14` | 1 |
| `0x18` | 16 bytes, meaning unknown (not an MD5 of the payload) |
| `0x28` | 0 |
| `0x2C` | file size minus `0x2C` |
| after | payload with embedded t3db databases |

**t3db checksums** (verified on the save's databases and on all 156 tables of the main database). All use CRC-32/MPEG-2 (polynomial `0x04C11DB7`, initial `0xFFFFFFFF`, no reflection, no final XOR).

- Header, 24 bytes: magic `DB\0\x08`; size at +8; table count `n` at +16; CRC of bytes 0..20 at +20.
- Directory: `n` entries of 8 bytes (short name, offset), then a CRC of the directory. Table offsets are relative to `24 + 8n + 4`.
- Each table: CRC of its first 32 bytes at +32; its last 4 bytes are the CRC of everything from +36 up to them.

Anything that edits a save or database must recompute both layers.

## 9. Configuration loading

- A loader at `0x513100` reads a named file into a single key/value store. It has 61 call sites. The parser is at `0x512FC0`; keys read by the code have the form `SECTION/KEY`.
- A later value for an existing key **overwrites** it (`0x512730`).
- The career files are loaded when the career side is constructed (function at `0xE38500`).
- At boot (`0x407B80`) the game also tries a set of root names through the same loader, including `career.ini`, `player.ini`, `user_initialplayers.ini` and `cl.ini`. `0x407E00` loads `test.ini`, then a file named by a `USERINI` argument (default `user.ini`). None of these career-named files was found in the install.
- Not established: whether the loader reads loose files from the game folder, or only the archives. *Inferred:* even if it does, a boot-time file could not override keys that the career files set later.
- Lua and ini names of note in the exe: the paths are literal, for example `cmsettings.ini` at `0x301F770`.

## 10. What a loader DLL or data mod could change (all inferred, none tested)

No game file would need editing in any of these.

| Approach | What it reaches | Open work |
|---|---|---|
| Serve replacement ini, csv, compdata or Lua content when the game loads them (hook at or below `0x513100`, or the file system under it) | Almost every rule in sections 4 to 7 | Find the common file-open path; compdata and Lua may not go through `0x513100` |
| Write into the config store after the career files load | Any `SECTION/KEY` value | Confirm when values are read (once at start or on each use) |
| Add or replace Lua | Stories, objectives, events and news, through the existing native API | Find the script load path and registration |
| Change database rows in memory | Squads, budgets, calendar, career state | Locate the in-memory database API |
| Edit saves outside the game | Career state | Confirm the career container and the unknown 16 bytes |
| Hook the engine DLL | Scheduling, standings, advancement, sim | Plain on disk, loaded as a plug-in; exports are only init and deinit |

**Fixed limits** come from table caps and field ranges: 42 players in a squad, 3 scouts, 16 youth players, 25 news items, a season counter up to 15, and the `fce_*` sizes. Raising them means changing the schema and the code that assumes it. Adding leagues would need compdata plus `leagues` and `leagueteamlinks` rows within the spare capacity.

**Testing aid.** The soak-test ini names `SKIP_BOOTFLOW`, `CAREERMODE_SOAK_AUTOSTART` and `CAREERMODE_SOAK_TIMEOUT`, and `cmsettings.ini` has a `[SOAK]` section. Whether the retail build honours them is unknown.

## 11. Online behaviour

- The server logs examined contain no career-specific request. There is no sign that a career has been played against the local server.
- The store catalogue lists the Creation Centre "Career Mode Pack" (entitlement tag `CCCAREERMODE`), which gates Creation Centre teams and leagues in career.
- The exe builds a `CareerStats` document with a version, player career figures (appearances, goals, awards, international caps and goals) and manager career figures (wins, draws, losses, goals for and against, trophies, awards). Writer `0x99D7A0`, called from `0x9EB270`, which also refers to the profile settings sync; reader `0x99D8D0`. *Inferred:* it is synced with the profile. The transport is **not confirmed**.
- Other names: a career leaderboard update, leaderboard data, an "EA SPORTS Football Club hub closed" message and a career telemetry manager.
- The local server answers the general EA SPORTS Football Club calls (`server/blaze/src/easw.rs`, `re_notes/easfc.md`); nothing there is specific to career.

## 12. Open questions

1. Which groups a real career save holds, and the meaning of header bytes `0x18`-`0x27`.
2. Whether a player-manager career is reachable.
3. The file-open path for ini, compdata and Lua, and whether loose files are honoured.
4. How `CareerStats` travels, and what online calls a live career session makes (needs one played session with the server logging).
5. Whether the debug menus or soak switches work in retail.
