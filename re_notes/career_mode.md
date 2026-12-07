# FIFA 13 Career Mode (Manager and Player): static record

Date: 2026-12-05, extended 2026-12-07. Static analysis only: the player's own install (read-only), the decrypted memory image of `fifa13.exe`, the shipped database meta, and server logs. Nothing here was tested in a running career.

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

### 3.3 The database at run time (established 2026-12-07)

Career code reads and writes its tables through **FCEData**, a small SQL-like layer over the in-memory t3db tables. It is not a text query language: each query is built from parts, and tables and columns are named by strings. Pointers to the name strings sit in a table near `0x3CB6C4C` for tables and `0x3CB7xxx` for columns (for example `players` at `0x3CB6C50`, `teams` at `0x3CB6C88`, `playerid` at `0x3CB71A8`, `teamid` at `0x3CB73BC`, `transferbudget` at `0x3CB7414`).

| Step | Function | Notes |
|---|---|---|
| New query (type, table name) | `0x1985E30` | Type 1 is SELECT and 3 is UPDATE (both seen). `FCEDataQueryTableName` |
| Select a column | `0x1985EE0` | `FCEDataQuerySelectItem` |
| Set a column (UPDATE) | `0x1986150` | (column, value). `FCEDataQueryUpdateItem`; also `0x19860C0`, `0x19861C0`, `0x1986240` |
| Where (column, operator, value) | `0x1985F60` | Operator 0 is equals. `FCEDataQueryWhereItem`; also `0x1985FD0`, `0x1986050` |
| Sort | `0x19862B0` | `FCEDataQuerySortItem` |
| Run | data object's method `+4` (query, &result) | The object a manager holds; results go through `T3dbDataResultsCursorInterfaceImpl` |
| Result | `0x1986490` init, `0x19864A0` row count, `0x19864B0` (column, row) integer, `0x1986680` free | |
| Free the query | `0x19863E0` | |

Examples: `GetPlayerDBValue` (`0xD9AF50`) runs `SELECT <column> FROM players WHERE playerid = <id>`, and `UpdateTeamBudget` (`0xD9ECB0`) runs `UPDATE teams SET transferbudget = <value> WHERE teamid = <id>`.

**Finding managers.** Career objects find each other through the "HubDino" registry: a type-index function (for example `0x197A100`) gives an index, and the object is at `[hub + 0xC + 16 × index]`. The natives use the hub at `0x3D769B8`.

*Inferred:* a loader hook with access to a data object could run the same queries: read awards, Team of the Week and player rows, and write attributes or budgets. That makes FUCM's permanent rises a plain UPDATE on `players`. Temporary boosts still need §13 question 6: an UPDATE before a match and its reverse afterwards would also reach the save if the game saves in between.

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

### 5.10 In-match attribute modifiers (established 2026-12-07)

Career already changes players' attributes for a match, without touching the database. FUCM's special cards and chemistry are the same kind of change.

- **Career side.** `AttributeModifierManager` (method table `0x300B5D0`, made by the manager factory `0xC8A240` through `0xD973D0`) is switched on by `CAREERMODE_MANAGERS/ATTRIBUTEMODIFIERMANAGER` and tuned by `[ATTRIB_MODIFIER]` in `cmsettings.ini` (read at `0xDEEB30`). The settings: away dice `AWAY_MOD_LOW` 94 and `AWAY_MOD_HIGH` 103, `CAPTAIN_BASE` 70, `FORM_BASE` 60, `LOWEST_ATTRIB_VAL` 20, derby and rival aggression, match importance bands, **`MAX_DELTA` 8** (the most any modifier moves an attribute, *inferred*), and weights for picking the captain.
- **Modifier values.** `gpattributemodifiers.txt` (path pointer at `0x3CB745C`, parsed at about `0xDD0800`) gives a row of 33 attribute deltas for each of: CAPTAIN; FORM (scaled by the player's form against a 6.4 base); TEAM_INSPIRED and TEAM_RATTLED (a press conference on the whole team); PLAYER_INSPIRED and PLAYER_RATTLED (one player); and AWAY (a dice between 94 and 103, one point per step from 100). The 33 are, in order: acceleration, sprint speed, agility, balance, jumping, stamina, strength, reactions, aggression, tactical awareness, positioning, vision, ball control, crossing, dribbling, finishing, free kick accuracy, heading accuracy, long passing, short passing, marking, shot power, long shots, standing tackle, sliding tackle, volleys, curve, penalties, and the five goalkeeper attributes (diving, handling, kicking, reflexes, positioning).
- **Match side.** The match engine has its own modifier types, named by `0x14FAFA0`: 0 `TEAM_ATTRIBUTE_MODIFIER`, 1 `TEAM_CHEMISTRY_MODIFIER`, 2 `TEAM_MORALE_MODIFIER`, 3 `PLAYER_ATTRIBUTE_MODIFIER`, 4 `PLAYER_MORALE_MODIFIER`, 5 `TEAM_FITNESS_MODIFIER`, 6 `PLAYER_FITNESS_MODIFIER`, 7 `TYPE_INJURY`, 8 `REFEREE`, 9 `CONTROLLER`, 10 `GOALKEEPER`, 11 `SPECIAL`, 12 `TEAM_SKILL_MOVE`, 13 `PLAYER_SKILL_MOVE`, 14 `COUNTER`. Each modifier has an id, a time and a value (debug printer `0x14FB4A0`). The same string block also names match rules (`NO_SPRINT`, `NO_OFFSIDE`, `NO_BOOKINGS`, `CLOCK_SPEED`, `THROWIN_DIST`, `WIN_FOUL`, `MIRROR`, `POWERBAR`, `COMEDY_KICK` and others); what uses them is not known.
- **The request for attribute changes (established).** `0x8F53D0`, slot 34 of a game-services interface (method table `0x2FAA968`, made at `0x975280`; slot neighbours include `ShowBusyIndicator`), sends `FCEGameModes::Internal::ModifyInGameAttributesSetupMessage` with a `...ReturnMessage` for the reply, both message type `0x1C` (classes made at `0x1090DA0` and `0x1090DE0`). The reply carries a pointer to **33 values**, one player's attributes in the order of `gpattributemodifiers.txt`, plus two output values; it is sent on the bus at `[this+0x266D0]` (method `+0x1C`). Its arguments are: player id, team id, a pointer to the 33 values, a flag, and pointers to two integers. The reply (`0x1090DE0`) holds the caller's pointers (`+0x18` the 33 values, `+0x20` and `+0x24` the integers), so **the answer is written straight into the caller's buffers**; nothing is copied back.
- **Who asks, and how the answer is used (established, 2026-12-07).** The in-match player build `0x931C90` (called from `0x981350`, team setup for a match) loops over the squad rows (up to 42) and, for each player, takes the game-mode interface as its fifth argument (null when there is no game mode). At `0x932528` it calls slot 34 with the `playerid` and `teamid` read from the `players` and `teamplayerlinks` tables, 33 values **all set to -1**, a flag (cleared when `[arg1+0x12E8]` is set), and two player bytes (`+0x486` and `+0x485`), which it writes back afterwards. Then, for each attribute *i* (`0x932550` to `0x9326BD`):
  - **base** = slot 9's value (`+0x24`, 33 values; empty in every class seen, so -1), otherwise the `players` column named by the table at `0x3CA49B8` (acceleration … gkpositioning, the same 33 in the same order); slot 29 (`+0x74`) may then adjust it (empty in the classes seen);
  - **change** = a value from per-position tables (`0x3CA67D0` or `0x3CA5960`, picked by `+0x4B4`, indexed by `+0x3C0` up to 27) scaled by the player byte `+0x44F` and `0x3CA7640`, *inferred* a position or fatigue effect;
  - **in-match value** = base + change, **unless slot 34's answer for that attribute is above 0, which replaces it.** The result is clamped to 0–127 (base to 0–99) and stored at player `+0x42D + i` (base at `+0x40C + i`).
  - The two bytes then feed `0x8F00A0`, which works out player traits from the attributes and height (`+0x3B4`, compared with 188 and 195); what the bytes are is not known.
- **Which classes answer.** Two classes share the interface. `0x2FAAAF8` has slot 34 empty (`0x95C200`, `ret 0x18`). `0x2FAA968` (the FCE game-mode side, career's engine) sends the message on its bus; the career code that fills the answer (*inferred:* AttributeModifierManager, with `MAX_DELTA` and the `gpattributemodifiers.txt` rows) was not found statically. The bus pointer `[this+0x266D0]` is set at run time (its only direct write puts in a default), and a switch on message type at `0xA9BAC0` turned out to serve another message family (its case `0x1C`, `0xA5D8C0`, reads a `LEAG` tag).
- **What this means for FUCM (inferred).** The hook point is slot 34 of `0x2FAA968` (`0x8F53D0`), a method table pointer the loader can swap in memory. FUCM's version calls the original (so career's own captain, form, press and away effects stay), then, for each attribute it boosts, writes an absolute value above 0. Because an answer replaces base + change, FUCM must start from the career's answer where there is one, and otherwise from the player's base plus the same change (or apply its boost afterwards to `+0x42D`). Nothing is written to the database, so a temporary boost needs no undoing.
- *Inferred:* UT's chemistry reaches a match as `TEAM_CHEMISTRY_MODIFIER`, and career's captain, form, press and away effects as attribute modifiers. The per-player attribute route is found (above); chemistry's route is below.
- **How chemistry changes a player in a match (established, 2026-12-07).**
  - Every match player has a description (inside the match player object at `+0x2C`, made at `0x155F120`, `0x155F7A0`, `0x155F980`, `0x15674E0` and `0x1567730`, defaults weight 85 and height 180). It holds `fatigue` at `+0x108`, **`teamChemistry` at `+0x10C`** and `morale` at `+0x110`, integers 0–100 (field names from the description's text reader `0x77A830` and writer `0x77A400`).
  - The match's `PlayerAttribute` object (method table `0x30A1A24`, built at `0x1401790` inside `AttributeInterface` `0x1401B00`) has three switches: `+0x261` morale (match setting `+0x6F9F` and ini `AI_USE_MORALE_EFFECTS`), `+0x262` chemistry (match setting `+0x6FA0` and ini `AI_USE_TEAM_CHEMISTRY`), `+0x263` match modifiers (match setting `+0x6F9E`).
  - Its update `0x13FA900`: chemistry factor = `teamChemistry` × 0.01, or 0.5 when chemistry is off; morale factor = `morale` × 0.01, or 0.5 when off. With modifiers on, the match adds a player modifier (`0x15047E0`, by player) to morale and a team modifier (`0x1504830`, by the description's `+0xC`) to chemistry. Each is limited to 0–1, and **the two are averaged: (chemistry + morale) × 0.5**, so 0.5 is neutral.
  - `0x13D5070` then, for each of the 33 attributes (floats from `+0x174`), reads that average off the attribute's own curve (a table of points with a count and a step, in the tuning object at `[this+0x28]`, from `+0x16EEC` on) and adds the result × 0.01 to the attribute. **The size of chemistry's effect is therefore tuning data loaded at run time, not code**; the curves' values need a memory snapshot or the tuning file.
  - A `Gameplay::TeamChemistryCard` message also exists (24 bytes: id, a value, -1, a value, a byte flag, a float; built by `0x77E0A0`, posted by `0x413550`), but the only direct sender found is a counter-driven one (`0x416C20`) that looks like a debug cycle.
  - *Inferred, for FUCM:* chemistry and morale share one factor, so FUCM's chemistry can be set per player through `teamChemistry` (the narrower range the design asks for is a matter of the values written), or bypassed by writing final attributes through slot 34 (above). Not yet found: who sets `teamChemistry` before a normal match (career, kick-off and UT).

## 6. Player Career

- Fifteen objective types, defined in `papseasonobjectivedata.csv` and `papmatchobjectivedata.csv`: appearances, create goals, goals, assists, chances created, pass percentage, shot conversion, clean sheets, goals conceded per game, average rating, key dribbles, successful crosses, tackle success, fouls, saves to goals conceded.
- `scripts/papseasonobjectivemanager.lua` and `papmatchobjectivemanager.lua` choose by position. The match objective always includes average rating.
- `playasplayer.ini`: chance the manager agrees to a transfer or loan request by number of requests, minimum benched games, a selection bias in the user's favour, feedback threshold.
- State is in `career_playasplayer`, its history table and `career_playermatchratinghistory`. Requests are limited by the counters there.
- Growth uses the same system with its own XP factor (5.5).

## 7. Lua scripts and the engine API

52 scripts hold 631 functions. `eventtriggers.lua` provides the entry points (about to start the mode, new season, job switch and change, main competition scheduled, pre-season complete and others). `storylinestuning.lua` holds story tuning values. The exe carries Lua 5.1.3.

### 7.1 The script runtime (established 2026-12-07)

- **Class.** `GameModeServices::ScriptService`, vtable `0x3055838`, 0x38 bytes. `0x112FB00` creates it during boot (called from `0x43AB50`) and registers it with the service locator (`0x12D9340`) under id `0xD6DD491`. It has its own allocator (`CM-Lua-Alloc`, `CM-Lua-Realloc`). Fields: `+4` the `lua_State`, `+0x10` the file service, `+0x18` the allocator, `+0x28` the code buffer (`ScriptService::mLuaCodeBuff`), `+0x2C` a "scripts loaded" flag, `+0x30` the buffer's size.
- **Loading** (vtable slot 10, `0x112F890`). Runs once: it returns at once if `+0x2C` is set. It reads 41 scripts, named by a pointer table at `0x3CC8DD8` (`News.lua` first, `FoulLanguage.lua` last), each at `dlc/dlc_FootballCompEng/dlc/FootballCompEng/data/Scripts/<name>`, through the game's file service: service `0xD91465A`, interface `0xD91465B`, method `+0x10`, which takes (allocator, path, &size). It joins them into **one buffer**, each followed by a newline, and sets `+0x2C`.
- **Running** (slot 6, `0x112F020`). Compiles a string with `luaL_loadstring` and runs it with `lua_pcall`. It then fetches a global function by name (`lua_getfield` on `LUA_GLOBALSINDEX`), pushes the caller's arguments through each argument object's method `+4`, and calls it with `lua_pcall`. On a compile or runtime error it writes the code buffer to `fifa_live_lua_codebuff.txt` or `fifa_live_lua_codebuff_runtimeerr.txt` in the working folder (a debug dump; the "fifa_live" name is only the file's). *Inferred:* the string compiled is the code buffer, so each event runs the whole joined script before calling its function.
- **Lua 5.1 functions** (by their call shapes): `luaL_loadstring` `0x207F890`, `lua_pcall` `0x207E3D0`, `lua_getfield` `0x207DEC0`, `lua_setfield` `0x207E0F0`, `lua_pushcclosure` `0x207DD80`.
- Other script users with their own lists: the objective managers (`PAPSeasonObjectiveManager.lua`, `PAPMatchObjectiveManager.lua`, `ManagerModeSeasonObjectiveManager.lua`), commentator notes (`CommentatorNotes_*.lua`, with its own 50-entry native table at `0x3D80460`, registered by `0x1127F40`) and `Radio.lua`.

### 7.2 Native functions (established 2026-12-07)

The career registers **394 natives**, listed with argument counts and addresses in `career_lua_api.md`. The table at `0x3D756F0` has room for 400; its count is at `0x3D769B0`, and `0xC99770(L)` registers it. The shipped scripts call 329 of them; the other 65 are registered but unused, among them `IsSoakRunning`, `TestParseString` and several debug helpers.

Groups that matter for a mod:
- **Money and transfers:** `GetTeamBudget`, `UpdateTeamBudget`, `GetRemainingUserTeamBudget`, `CreateOfferForPlayer`, `ForceTransfer`, `ForceAcceptTransferOffer`, `ForceUserPlayerOntoTransferList`, `ForceCPUPlayerOntoTransferList`, `RemoveCPUPlayerFromTransferList`, `GenerateTransferActivityForTeam`, `FindSuitableTeamsForPlayer`, `FindSuitableReplacementPlayer`, `IsWithinTransferWindow`.
- **Players:** `GetPlayerAttribute`, `GetPlayerOverall`, `GetPlayerPotential`, `GetPlayerDBValue`, `GetPlayerWage`, `OverridePlayerContract`, `PlayerContractAccept`, `RetirePlayer`, `InjurePlayer`, `ModifyPlayerMorale`, `QueryPlayersByDBOverall`, `QueryPlayersByPotentialAndAge`, `HasPlayerTrait`.
- **Club and board:** `ModifyBoardConfidence`, `ModifyTeamPrestige`, `GetTeamOverall`, `PickTeam`, `AddPrimaryObjective`, `AddSecondaryObjective`, `AddMatchObjective`.
- **Results and stats:** `GetPlayerMatchRating`, `GetManOfTheMatch`, `GetPlayerStat`, `IsPlayerTopInStat`, match incidents, fixtures and league tables.
- **Presentation:** news (`CreateNews`, `SetNewsHeadline`, `AddParagraph`, `SendNews`), email (`SetEmailSubject`, `SetEmailBody`, `SendEmail`), stories, popups (`ShowPlayerPopup`), dates (`AddDaysToCurrentDate`, `MarkDate`, `AddDateEvent`).

No native gives a player a new attribute value, and none writes the squad database directly.

### 7.3 What this allows (inferred, not tested)

- **New or replacement Lua without touching game files.** The loader DLL can replace vtable slot 10 with a wrapper that calls the original, then appends its own Lua to the buffer: allocate the new buffer with the same allocator (`+0x18`, method `+8`) and update `+0x28` and `+0x30`. Code compiled later in a Lua chunk replaces earlier global functions of the same name, so appended code can both add functions and replace any of the 631.
- **New natives.** A wrapper around `0xC99770` can register more C functions with the same two Lua calls after the game's own. The six spare entries in the table are another way.
- Together these give a two-way bridge between career scripts and the FUCM server inside the DLL: scripts get FUCM natives to call, and FUCM gets the 394 career natives (budgets, offers, morale, news, email) through its own Lua.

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
- **How the loader reads a file (established 2026-12-07).** It calls method `+4` of a file interface at `[this+0x20]` with (category, name, 0, &size), or method `+0` with the category `System`, and gets a whole-file buffer back. It turns a UTF-8 byte-order mark into carriage returns, parses the buffer, then frees it through method `+8`. A hook on that interface would see every config file by name.
- **The file system underneath (established).** It is RenderWare's `rw::core::filesystem::Manager`. It has two archive devices, `big:` and `bigm:` (`BigFileLoader`, set up at `0x1299990`), and one native device per drive letter, made at `0x5B0100` from `GetLogicalDrives`. A path with no device prefix gets the manager's default prefix (`manager+0x70`). The device is then chosen by matching names along the manager's device list at `+0x28` (`0x5AE780`). `patch.big` is mounted at boot (`0x40E816`) if it exists. `0x1295A50` (`GameFrameWork::FileSystem::LoadFileNoAssetStream`) is a synchronous whole-file load through the same queue.
- **Still not established:** whether a loose file in the game folder takes the place of an archive entry. Answering it means following the default prefix and the archive device's lookup order. For a mod the question matters less now: §7.3 changes the Lua and §10 changes the config files without any file on disk.

## 10. What a loader DLL or data mod could change (inferred, none tested)

No game file would need editing in any of these.

| Approach | What it reaches | Open work |
|---|---|---|
| Serve replacement ini content when the game loads it (the file interface at `[this+0x20]` that `0x513100` calls, §9) | Every `SECTION/KEY` rule in section 5 | Lua goes through its own file service (§7.1); compdata's path is not yet traced |
| Write into the config store after the career files load | Any `SECTION/KEY` value | Confirm when values are read (once at start or on each use) |
| Add or replace Lua (§7.3) | Stories, objectives, events, news, budgets, offers, morale, through 394 natives | Load path and registration found (2026-12-07); the wrapper is unwritten |
| Change database rows in memory | Squads, budgets, calendar, career state | Locate the in-memory database API |
| Edit saves outside the game | Career state | Confirm the career container and the unknown 16 bytes |
| Hook the engine DLL | Scheduling, standings, advancement, sim | Plain on disk, loaded as a plug-in; exports are only init and deinit |

**Fixed limits** come from table caps and field ranges: 42 players in a squad, 3 scouts, 16 youth players, 25 news items, a season counter up to 15, and the `fce_*` sizes. Raising them means changing the schema and the code that assumes it. Adding leagues would need compdata plus `leagues` and `leagueteamlinks` rows within the spare capacity.

**Testing aid.** The soak-test ini names `SKIP_BOOTFLOW`, `CAREERMODE_SOAK_AUTOSTART` and `CAREERMODE_SOAK_TIMEOUT`, and `cmsettings.ini` has a `[SOAK]` section. Whether the retail build honours them is unknown.

## 11. Awards (established 2026-12-07)

Read from the exe's award classes, `cmsettings.ini` and the English text in `data/loc/locale.big` (decoded with `tools/re/loctext.py`).

- **Player awards:** Team of the Week, Player of the Month, Best Player of the Competition, Best Team of the Competition, Golden Boot, Player of the Year, Club Player of the Year, Best Goalkeeper of the Competition. **Manager awards:** Manager of the Month and Manager of the Season.
- Award classes in the exe: `TeamOfTheWeekAward`, `PlayerOfTheMonthAward`, `LeaguePlayerOfTheYearAward`, `TeamOfTheCompetitionAward`, `ManagerOfTheMonthAward`, `ManagerOfTheSeasonAward`. Each sends its own news item.
- **Team of the Week** is 11 players (`[AWARDS]`: 1 GK, LB, RB, LM, RM; 2 CB, CM, ST), stored in `career_teamofweek` (player, match rating, weeks won 0..5, month).
- Award history is in `career_playerawards` (team, type 0..30, season, player, count, competition object) and `career_managerawards`. How the type numbers map to the award names is not established.
- The text has a "Team of the Year Award", and a Player Career objective asks to "Get on the Team of the Year". No Team of the Year class exists, though. *Inferred:* it is the league's Team of the Competition.
- `MIN_NUMBER_GAMES_RATING = 15`: awards decided by the best match rating need 15 games (Team of the Week excepted). The `USER_*` keys can force the user's figures, a testing aid.

## 12. Online behaviour

- The server logs examined contain no career-specific request. There is no sign that a career has been played against the local server.
- The store catalogue lists the Creation Centre "Career Mode Pack" (entitlement tag `CCCAREERMODE`), which gates Creation Centre teams and leagues in career.
- The exe builds a `CareerStats` document with a version, player career figures (appearances, goals, awards, international caps and goals) and manager career figures (wins, draws, losses, goals for and against, trophies, awards). Writer `0x99D7A0`, called from `0x9EB270`, which also refers to the profile settings sync; reader `0x99D8D0`. *Inferred:* it is synced with the profile. The transport is **not confirmed**.
- Other names: a career leaderboard update, leaderboard data, an "EA SPORTS Football Club hub closed" message and a career telemetry manager.
- The local server answers the general EA SPORTS Football Club calls (`server/blaze/src/easw.rs`, `re_notes/easfc.md`); nothing there is specific to career.

## 13. Open questions

1. Which groups a real career save holds, and the meaning of header bytes `0x18`-`0x27`.
2. Whether a player-manager career is reachable.
3. Whether loose files are honoured (§9), and compdata's load path. The Lua and ini paths are found (§7.1, §9).
4. How `CareerStats` travels, and what online calls a live career session makes (needs one played session with the server logging).
5. Whether the debug menus or soak switches work in retail.
6. **Mostly answered (§5.10):** the match build asks the game mode for each player's 33 in-match attributes (slot 34, `0x8F53D0`), and an answer above 0 replaces the value, so FUCM can set any attribute for a match without touching the database. Still open: the career code that fills the answer, the two player bytes it also returns, and how team chemistry enters the match. Earlier leads: Where the career reads a player's attributes for a match, and whether a temporary change there (FUCM special cards, §14) can be made and undone without the save keeping it. Likewise where team chemistry enters the match. Leads so far (2026-12-07): `0xB86100` reads the attribute columns (`acceleration` to the goalkeeper attributes) of one player by `playerId` from `players`. Its caller `0xB88B70` is reached only through a virtual call, so its owner is not yet known. `0x93F710` reads the whole player record, about 170 columns (attributes, traits, animation codes, accessories), for the squad database buffers (`SquadsBuffer`, `LiveDB...` at `0x97D990` and `0x97DCF0`) and for `0x95F240`. Neither is yet tied to the moment a match starts. `0xB86100`'s only route is `0xB88B70` (through the thunk `0xB88D40`), one of four alternatives tried in turn by `0x5E59B0` for a player object holding its id at `+0x3A8`. That function then updates rows with a second database API (`0x48xxxx`). *Inferred:* this is a path that saves an edited or created player (for example a Virtual Pro), not the match loader.
7. The database API is found (§3.3). Still open: how a loader hook gets hold of a data object safely, and on which thread queries may run.
8. Whether FUT's card and pack-opening screens, which live in the FUT module (`CardsDLLzf.dll`) and its Apt screens, can be shown from inside a career (FUCM's card reveals, §14).

## 14. FUCM: FIFA Ultimate Career Mode (design, 2026-12-07)

FUCM is this project's planned hybrid of Ultimate Team and Career Mode. These are the owner's design decisions so far; nothing is built yet.

- **Squad and transfers.** A career starts with a real club's squad. Players come only from the career's own transfers, loans, contracts and youth academy: no packs and no coins. Every player is shown as a UT-style card in the lineup.
- **Base cards** grow through FIFA 13's own development (§5.5) and through training: a weekly drill plan, plus playable drills for a bigger gain.
- **Special cards** are temporary cards that work like UT in-forms: a card with boosted attributes, whose overall is always worked out from the active attributes. The base card keeps developing underneath, so a +1 or +2 while a special card is active shows in the next one.
  - **In-form:** the career's own Team of the Week (§11) gives an in-form for the next matchweek.
  - **TOTS:** the league's Best Team of the Competition at season end.
  - **TOTY:** FUCM picks its own each January from the calendar year's match ratings across all leagues, best eleven by position. Players with fewer than 5 matches do not count; the more matches a player has, the more likely he is to place well.
  - **Player of the Month** (§11) and **Record Breaker** (records FUCM tracks itself) also give special cards.
  - Every special card (up to five, below) also leaves a **permanent rise** in the base card's attributes, and these add up: a player who earns five special cards ends up fairly better overall, not only while each card is active. Each special card permanently raises **up to five attributes**, by at most 15% for a low-rated player and at least 5% for one rated 90 or more. Each attribute's rise is also scaled by how strong that attribute is in matches, so the strongest (pace, for example) rise least. Permanent rises stack from **at most five special cards** per player. Later special cards still give their temporary boost, but no further permanent rise. All of this comes on top of the game's own development (§5.5), which keeps working as it does now. The percentage is of the attribute's current value: 60 finishing on a low-rated player rises by 9. The attributes are a mix of the position's key attributes, those behind the award and the player's best, and now and then his weakest key attributes.
  - The temporary boost changes **only** match attributes and the card's look, never wages, market value or transfer valuations. Those follow the base card, so the permanent rises do raise them over time.
  - **Temporary boosts**, smaller than FUT 13's: in-form +2 to +4, Player of the Month +3 to +4, TOTS +4 to +6, TOTY +5 to +7, Record Breaker +3 to +5. As in FIFA, every new special card is rated at least one higher than the player's previous one.
  - **How long they last:** in-form one matchweek; TOTS and TOTY four matchweeks each; Player of the Month and Record Breaker the whole of the next calendar month.
  - **Record Breaker** comes from club records and league records.
- **Chemistry** starts like UT's (links by league, club, nation and position) and grows the more players play together: two players with no link reach a full link after about 20 matches side by side. A link built this way fades three times slower than it grew once the two stop playing together, counted in gameweeks apart: for the first 30 it only trickles away, then over the next 30 it falls quickly, to no link at 60. As in UT, chemistry changes match attributes, raising them when it is good and lowering them when it is bad, but over a slightly narrower range than UT's, so it is neither as harsh nor as generous. The range is not yet set; FUT 13's own chemistry effect is to be measured first. A player who came from another club links through a former team-mate or a compatriot, or through matches played beside his neighbours.
- **Who it applies to.** Every player in the world, CPU clubs included, earns special cards, permanent rises and chemistry the same way. FUCM covers both Manager Career and Player Career, where the user's pro earns them too.
- **Potential.** Each special card within the five-card cap also raises potential, so a breakout youngster can pass his original ceiling. The rise depends on the card (in-form and Player of the Month +1, Record Breaker and TOTS +2, TOTY +3) and, like the attribute rises, is larger for low-rated players and smaller for those rated 90 or more. The exact scaling is not set.
- **Card look** as in FUT 13: colour by overall (gold 75 and up, silver 65 to 74, bronze below), and rare where the game's own FUT card database marks the player rare. Players missing from it (new, regenerated and youth players) are non-rare.
- **Chemistry and position.** Playing a player out of position lowers his chemistry, as in UT.
- **Training limits:** fatigue before the next match, a cap per week and per season, age and potential (young high-potential players gain most), and coach quality. Career has no coaching staff, so FUCM adds coaches using FUT 13's staff cards (head coach, fitness coach, goalkeeper coach, physio and so on). Clubs hire them from a staff list with the club budget and pay them wages; better staff cost more.
- **Transfers.** A player keeps everything when he moves: permanent rises, his special-card count, potential rises and records. His links start again at the new club under UT's rules.
- **Reveals.** Every new player (signings, youth promotions) and every special card variant is shown through FUT 13's pack-opening animation, card by card. The new card then automatically replaces the player's existing card in the squad.
- **Youth** is to be reworked. A youth player's reveal shows his potential card, rated at his potential rather than his current youth rating, and the card says so. Potential is given as a range that narrows as he develops, like a scouting report. How the card shows a range is not decided.
- **Starting it.** FUCM has its own menu item beside Career and Ultimate Team; ordinary careers are unchanged.
- Not part of FUCM: a Football Manager style front end that hands matches to FIFA. That is a separate, later idea.

**Seams, as far as known.** Award winners are in `career_teamofweek` and `career_playerawards` (§11), and FUCM's own Lua can call the career natives (§7.3). No award event for scripts has been found yet (the script events are the `ScriptManager::EM_*` list: days and months passing, matches, injuries, form, transfers). Applying a boost: no Lua native writes attributes, but career's own in-match modifiers (§5.10) are the natural route for temporary boosts and chemistry. `MAX_DELTA` (8) is the most career lets one modifier move an attribute; FUCM's boosts may need it raised. Cards in the lineup need the squad screens (§1), which take their data from native code.
