# FIFA 13 Ultimate Team: how the original game worked (web research, 2026-12-03)

Scope: PC / Xbox 360 / PS3, autumn 2012 to autumn 2013. All of this is web research, not reverse engineering. Where `re_notes/` findings from the game binary or live logs disagree with it, those win.

**Labels:** **[C]** Confirmed (two independent sources). **[S]** Single source. **[U]** Unverified (conflicting, inferred, or from another game year).
Several pages from one site count as one source. "(snippet)" means only a search-result extract was seen; the page itself was refused, gone (404) or had an expired certificate.
Source tags such as [MAN] are listed under **Sources** at the end.

---

## 1. New-club flow

### Intro
- **[C]** A new player picks a team captain, which starts a guided "Icebreaker" journey. [PCG] [EAMD snippet]
- **[C]** The captains named in press are Messi, Benzema, Błaszczykowski, Marchisio ([EAMD snippet], [PCG]) and Hart ([PCG]). Our PC build was observed offering Ribéry, Rooney, Messi, Lahm and Buffon, so the list evidently varied by build or region.
- **[U]** Nothing found describes the charity match, the practice auction, or what happens to the captain afterwards.

### Starter pack / starter squad
- **[S, official]** "When you first start FUT you are given a starter pack of players... 22 players from various leagues around the world, a manager, and some player contracts." [MAN]
- **[C]** The starter players are **bronze**. [PCG] ("you receive players of the Bronze category") [JPS] ("your basic starter pack, bronze team")
- **[C]** Players come out of packs with **7 contracts**. [MAN] [FT-START]
- **[U]** Number of silver players, if any: not found. No source mentions a silver or gold player in the starter pack.
- **[U]** Nation mix, position mix, rare/non-rare mix, manager tier: not found. The manual says only "various leagues around the world".
- **[U]** Starter kits, badge, stadium, ball, and consumables other than contracts: not found.
- **[U]** Whether the captain stays in the club (loan or permanent): not found. Loan players are a later-year feature (FIFA 15, search snippet only).

### Starting coins and FIFA Points (sources conflict)
- **[S]** "As in previous versions, we start with **zero coins**." [FT-START] [FT-WEBAPP] (one site)
- **[S] (snippet)** "At the start you have **500** gold coins; in the FUT store you can buy a bronze pack for 400 on top." [PSI, German review]
- **[U]** Which is right. Neither could be checked against a second independent source.
- **[U]** Starting FIFA Points: no source mentions any free starting points. Points were a paid currency.

### Free extras at the start
- **[S]** Web App login gave **two free standard packs**. [JPS-WEB]
- **[C]** Returning FIFA 12 players received **special reward packs**. [GRX] [ENUK snippet]
- **[S]** Returning players kept their club name and "EST" date unless they chose to rename (renaming reset the date). [FT-WEBAPP]
- **[S]** Early Web App access from 18 September 2012, for FUT 12 accounts that had a security question set between 7 March and 7 September 2012. [search snippet, GRX/Wikipedia result set]
- **[U] (snippet, forum)** FUT 12 coins did not carry over. [GF-WEBAPP]
- **[C]** Ultimate Edition: **24 gold packs, one a week** for 24 weeks. [FT-UE] [BR] [EA-UE snippet]. A missed week's pack expired. [FT-UE] [BR]
- **[S]** Pre-order / Season Ticket / edition bonuses added further packs. [PCG]

### Manager Tasks (tutorial checklist)
- **[C]** Completing **12 tasks** awards a **gold pack**. [FT-TASKS] [PCG]
- **[S]** Tasks: apply a contract; apply a fitness item; apply a morale item; change kit; change ball; change crest; change stadium; play a tournament match; play the TOTW Challenge; use Buy Now; list a player; play a Seasons match. [FT-TASKS]. They only counted in-game, not in the Web App.

---

## 2. Cards

### Tiers and squad shape
- **[C]** Bronze up to 64, silver 65 to 74, gold 75 and above. [FT-QS] [PCG] [GF-GUIDE snippet]
- **[C]** Each tier has a brighter **rare** variant. [FT-COL] [PCG]
- **[S]** Squad: 11 starters, 7 substitutes, 5 reserves (23). Up to 15 squads per club. [FT-WEBAPP] [FT-CAT]
- **[S]** Rating 0 to 100 and 0 to 5 stars; team chemistry 0 to 100. [FT-WEBAPP]

### Contracts
- **[C]** One contract is used per match by a player who gets on the pitch; an unused substitute keeps theirs. A player with none cannot play. [MAN] [FT-CONS]
- **[S]** Maximum 99. Only the manager on the bench uses contracts among staff. [FT-CONS] [FT-STAFF]
- **[C]** Any contract card works on any tier; matching tiers is best value. [MAN] [FT-CONS]
- **[S]** Matches added, by card and by the tier of the player receiving it (the page's table headings are garbled; verify): [FT-CONS]

| Contract card | on bronze | on silver | on gold |
|---|---|---|---|
| Bronze | 5 | 2 | 1 |
| Bronze rare | 12 | 6 | 3 |
| Silver | 8 | 10 | 8 |
| Silver rare | 18 | 24 | 18 |
| Gold | 11 | 11 | 13 |
| Gold rare | 24 | 24 | 28 |

Separate contract cards exist for players and for managers.

### Fitness, morale, healing, training [S, FT-CONS]
- Fitness maximum 99 **[C, MAN]**. It recovers by resting a match or by a card **[C, MAN]**. The manual advises keeping it above 75 to last 90 minutes.
- Morale 0 to 99, shown as low / neutral / high / very high. It starts neutral and follows results **[C, MAN]**.

| Card | Bronze | Silver | Gold |
|---|---|---|---|
| Fitness, one player | +20 | +40 | +60 |
| Fitness, squad | +10 | +20 | +30 |
| Team talk, one player | +20 | +40 | +70 |
| Team talk, squad | +10 | +25 | +30 |
| Healing, one injury type | +1 | +2 | +5 |
| Healing, all injuries (rare) | +1 | +2 | +4 |
| Training, one attribute | +5 | +10 | +15 |
| Training, all attributes (rare) | +3 | +6 | +10 |

- Healing values are matches removed from the injury. The guide lists foot, leg, knee, arm, head, back. Our client enum has shoulder and hip and no knee; trust the client.
- An injured player cannot be listed for sale; one out of contracts can.
- Training lasts one match, one boost per attribute, cap 99. Player and goalkeeper training: 21 cards each.
- Position change cards (20, all gold rare): RB↔RWB, LB↔LWB, RM↔RW, RW↔RF, LM↔LW, LW↔LF, CDM↔CM, CM↔CAM, CAM↔CF, CF↔ST.
- Formation change cards: 16 for players (gold) and 16 for managers (gold rare). Formations: 3412, 3421, 343, 352, 41212, 4222, 4231, 4312, 4321, 433, 4411, 442, 451, 5212, 5221, 532.
- Consumable pile: **50** by default, 75 with an EASFC Catalogue item. [FT-CONS] [FT-CAT] (one site)

### Injuries and suspensions
- **[C]** Injured and suspended players sit out for a number of matches; rest them in the reserves. [FT-WEBAPP] [BR]
- **[S]** An injured player resting in the squad recovers one match of injury per game played. [BR]
- **[U] (snippet)** In FUT 13 online matches an injured player could still play. [FT-INJ, one of the two pages]
- **[U]** Injury length range, suspension length for red or accumulated yellow cards: not found.

### Chemistry
- **[C]** Depends on preferred formation, preferred position, and links to team-mates by nationality, league and club, plus the manager. [MAN] [FT-CHEM]
- **[C]** Team chemistry target is 100; a manager adds to it. [FT-CHEM2] [PCG]
- **[C]** Manager contribution = formation bonus (bronze 2, silver 5, gold 10, only if the manager's formation matches) + 1 per starter of the manager's nationality (maximum 21). [FT-CHEM2] [PCG] (PCG: +1 per same-nation player, +10 for formation with a gold manager). [GF-BUILDER snippet] gives bronze as 1 instead of 2.
- **[S]** Fan-derived formula [FT-CHEM2]: squad chemistry = sum of individual chemistry + manager contribution. In-match effect weighted 75% individual, 25% squad. Individual = formation/position score (0 to 6) + link score (0, 1, 3 or 5) from the average link value (same league 1.0; same nation 1.5; same club 2.5; same nation and league 2.5; same nation and club 4.0).
- **[C]** Position adaptation is graded; goalkeepers cannot adapt. [MAN] [FT-POS]. Examples [FT-POS]: RB good RB/RWB, adapted LB/CB/RM; CB adapted RB/LB/CDM; CM adapted RM/LM/CDM/CAM.

### Managers and staff [S, FT-STAFF]
- Managers: nationality, formation, contracts; rare ones boost contract cards by gold 3%, silver 2%, bronze 1%. Team-talk boost also by tier. Total boost capped at **50%**. 151 managers claimed (our card DB has 185).
- Head coaches 36, goalkeeper coaches 36 (boost matching training cards 5 to 15%); fitness coaches 36 (1 to 5%); physios 42, six per injury type (5 to 15%, healing). Each capped at 50%.
- Staff work just by being in the club; no duplicates.

### Discard (quick-sell) values [S, FT-QS]
The player table fits these formulas (rounded; checked at sample ratings):

| Tier | Normal | Rare | In-form (any colour) |
|---|---|---|---|
| Bronze | 0.3 × rating | 0.75 × rating | 20 × rating |
| Silver | 1.5 × rating | 3.5 × rating | 70 × rating |
| Gold | 4 × rating | 8 × rating | 122 × rating |

| Other items | Bronze / rare | Silver / rare | Gold / rare |
|---|---|---|---|
| Contract | 3 / 12 | 13 / 37 | 32 / 63 |
| Team talk | 3 / 12 | 13 / 37 | 32 / 60 |
| Fitness | 3 / 12 | 13 / 37 | 32 / 56 |
| Healing | 3 / 12 | 13 / 37 | 32 / 60 |
| Training | 3 / 12 | 13 / 37 | 32 / 67 |
| Staff other than managers | 6 / 32 | 36 / 74 | 85 / 240 |
| Stadium, kit, badge | 3 / 13 | 14 / 37 | 31 / 60 |

Balls: 14 (bronze column of the page). Managers have per-name values (about 11 to 275); see the page.

---

## 3. Economy

### Match coins [S, FT-CALC; one site]
`total = completion award + skill award`
- Completion award: **325**, pro-rated if you leave early.
- Skill award = (bonuses + penalties) × DNF modifier (capped at 1 here) × mode multiplier.

| Bonus | Per unit | Cap | | Penalty | Per unit | Cap |
|---|---|---|---|---|---|---|
| Goal | 40 | 200 | | Goal against | −15 | −75 |
| Shot on target | 5 | 75 | | Foul | −1 | −20 |
| Successful tackle | 1 | 20 | | Card | −5 | −75 |
| Corner | 5 | 50 | | Offside | −1 | −15 |
| Clean sheet | 35 | 35 | | | | |
| Pass accuracy (per %) | 1 | 80 | | | | |
| Possession (per %) | 1 | 80 | | | | |
| Man of the match | 10 | 10 | | | | |

- Multipliers observed by the site: online seasons 0.81, offline seasons 0.53; each tournament its own.
- **[S]** A successful match pays roughly 500 to 600. [PCG]

### Unfinished matches (DNF)
- **[S]** Modifier starts at 1.00 [FT-START]; −0.25 per unfinished match, +0.02 per finished match, up to 1.25; values above 1 do not raise the payout. [FT-CALC]. The stated start value and cap are not fully consistent (the calculator example calls a clean record 1.25).

### Other coin sources
- **[C]** TOTW Challenge: single player, paid once per active TOTW; **1,000** on the top difficulty. [FT-TOTWC] [BR]. Scale [S]: Amateur 150, Semi-Pro 250, Professional 400, World Class 600, Legendary 750, Ultimate 1,000. EA's feature list also mentions weekly rewards for TOTW challenges. [EAFD snippet]
- **[S]** EASFC Catalogue coin boosts (200×5 up to 1000×15 and more); one active at a time; up to 82,000 in total by XP level. [FT-CATC] [FT-CAT]
- **[C]** Web App daily rewards and holiday daily gifts (coins or packs). [BR] [FT-GIFT]

### FIFA Points
- **[C]** New to consoles in FIFA 13 (PC had them in FUT 12); packs cost coins **or** points. [FT-FP] [VG]
- **[C]** Bundles: 100, 250, 500, 750, 1050 (50 bonus), 1575 (75), 2200 (200), 4600 (600). [VG] [FT-FP]
- **[S]** About 1 FP = 50 coins at the store. [FT-FP]

### Store packs

Superseded by `fut13_packs.md`, which is fuller.

| Pack | Coins / FP | Contents | Status |
|---|---|---|---|
| Bronze | 400 | not found (mixed items: players, kits, crests, coaches, training) | **[C]** price [PSI snippet] [JPS] |
| Gold | 5,000 / 100 | 12 items, mostly gold, 1 rare | **[C]** [PCG] [VG] [EA-UE snippet] [FT-UE] |
| Premium Gold | 7,500 / 150 | more rares (count not found for FIFA 13) | **[C]** price [PCG] [PSTR snippet] |
| Premium Gold Jumbo 15K (Happy Hour) | 15,000 | 24 items, 7 rare | **[S]** (snippet) [PSTR-HH] |
| Gold Players Premium (limited) | 25,000 / 350 | 12 players, mostly gold, 3 rare; limit 5 | **[S]** [BLOG] |

- **[U]** Premium bronze, silver, premium silver prices and contents: not found for FIFA 13. Later years use 750, 2,500, 3,750.
- **[C]** "Happy Hour" limited packs and double-chance promotions existed. [FT-PACKS] [BLOG]
- **[S]** Bought but unopened packs sit in "My Packs"; opened but unassigned cards sit in an unassigned pile. [FT-UE] [FT-WEBAPP]

### Transfer market
- **[S]** EA takes **5%** of each sale. [FT-TRADE] (a later EA forum post says the same, year not tied to FIFA 13)
- **[S]** Default sizes [FT-CAT]; the same site repeats the trade pile figure [FT-WEBAPP]:

| Pile | Default | With Catalogue item | Item cost |
|---|---|---|---|
| Trade pile | 30 | 40 | level 12, 500 FCC |
| Watch list | 30 | 50 | level 20, 500 FCC |
| Consumables | 50 | 75 | level 2, 500 FCC |
| Squads | 15 | 16 | not captured |

- **[S]** Default auction duration 1 hour; longer options include 3 and 6 hours. A bid in the last 15 seconds resets the clock to 15 seconds. [FT-TRADE] [FT-WEBAPP]
- **[S]** Listings have a start price and a Buy Now price; 150 is the usual floor quoted. [FT-TRADE]
- **[S]** Search filters by players, staff, kits and badges, training, development, stadiums, balls. Direct trade offers were possible with friends. [FT-WEBAPP]
- **Prices [S]:** cheap bronze players about 150 coins [GF-BUILDER snippet]; bronze contracts 200 to 250 [JPS]; gold contracts 400 to 600 early on [PCG]; rare position cards CAM-CM 6,000 to 10,000 [FT-EXP]; TOTY cards over 1,000,000 [FT-TOTY].
- **[U]** Maximum price, per-card price ranges (EA introduced them in later years), full duration list: not found.

---

## 4. Modes

### Seasons
- **[C]** FUT has Seasons with **5 divisions** (new in 13), **10 matches** per season, single player and online. [MAN] (10-game seasons, written about Seasons generally) [EAFD snippet] [FT-PRIZE]. New club starts in division 5 **[S]** [GF-GUIDE snippet].
- **[S]** Points thresholds and prizes [FT-PRIZE] (gaps are the page's own):

| Mode, division | Title | Promotion | Hold | Relegation |
|---|---|---|---|---|
| Online 1 | ≥21: 8,000 + pack | n/a | 12–20: 6,750 | <12: 3,400 |
| Online 2 | ≥17: 10,000 | 14–16 | 8–13: 5,600 | <8: 3,550 |
| Online 5 | ≥12: 2,000 | 9–11: 1,600 | 850 | n/a |
| Single 3 | ≥21: 6,500 | 18–20 | 12–17: 3,650 | <12: 0 |
| Single 4 | ≥18: 4,500 | 15–17: 3,600 | 9–14: 2,500 | <9: 0 |
| Single 5 | ≥15 | 12–14 | n/a | n/a |

The page's columns for some rows are ambiguous; treat the numbers as approximate.

### Tournaments (cups)
- **[C]** Single-player and online tournaments, some with squad entry criteria. [FT-TOUR] [BR]
- **[S]** Four matches to win; prizes only for winning the final. [FT-TOUR]
- **[S]** Permanent cups (online / offline coins, plus pack): Gold Cup 2,000 / 1,000 + gold pack; Silver Shield 1,250 / 600 + silver pack; Bronze Challenge 1,000 / 500 + premium bronze pack (+ bronze contract pack). [FT-PRIZE]
- **[C]** EA also ran rotating tournaments with their own entry rules and prizes. [FT-TOUR] [PCG]
- **[S]** Injuries carry on during a tournament; you can leave, play other matches and resume later. [BR]

### TOTW Challenge
- **[C]** Play the Team of the Week offline at a chosen difficulty. [FT-TOTWC] [BR] [FT-TASKS]

### Leaderboards [S, FT-WEBAPP; GF-GUIDE snippet agrees there are four]
- **Match Earnings** (coins from matches and tournaments), **Trading** (profit), **Club Value** (sum of player values), **Top Squad** (rating and chemistry of the best squad).
- Views: top 100 or friends; all time, month, week; compare with another club. Season Ticket holders are marked.

### Friendlies
- **[U]** Nothing found about FUT 13 friendlies (contracts, fitness, rewards).

---

## 5. Special cards and live content

| Type | Colour | When | Notes |
|---|---|---|---|
| TOTW in-form | black | weekly, Wednesday 6pm UK to next Wednesday, week 1 = 19 Sep 2012, to week 52 (11–18 Sep 2013) | **[C]** weekly black cards [FT-COL] [BLOG]; dates **[S]** [FT-TOTW] [FUTWIZ]. 11 + subs + reserves. In packs only that week, then market only. |
| TOTY | blue | 7–13 January 2013 | **[S]** [FT-TOTY]. GK and defenders 7–9, midfielders 9–11, attackers 11–13. First year of the event [S]. |
| MOTM | orange | from late January 2013; each in packs about 24 hours | **[C]** [FT-MOTM] [BLOG]. First: Gervinho [S]. International and club MOTM both orange. |
| TOTS | blue | May–June 2013 | **[C]** [FT-TOTSX] [BLEACH] [BLOG]. One week each. |
| Record Breaker | red/blue **[U]** | date not found | **[C]** Messi 91 CF, goals in a calendar year [WEFUT] [search snippet] |
| Special | light blue with red stripe | rare one-offs | **[S]** [FT-COL] |
| Purple | purple | unclear | **[U]** FT-COL (Aug 2012) calls purple international MOTM; FT-MOTM says EA merged it into orange; FT-QS still lists purple as an in-form colour. |
| Transfer cards | normal colours | January, April, July–September 2013 | **[S]** [FT-TRJ] [FT-TRA] [FT-TRS]. New-club version enters packs; old version stops dropping but stays in circulation. |
| Upgrade ("UP") cards | normal colours | mid-season | **[U]** mentioned in [FT-TRADE]; no list or dates found. |

- **TOTY XI [S, FT-TOTY]:** Casillas; Dani Alves, Sergio Ramos, Piqué, Marcelo; Xabi Alonso, Xavi, Iniesta; Messi, Cristiano Ronaldo, Falcao. (Messi TOTY is rated 98 [WEFUT snippet].)
- **TOTS schedule [S, FT-TOTSX]; MOTM/TOTS overlap corroborated by [BLOG]:** Most Consistent Never IF (gold, and silver/bronze) 8 May; Premier League 15 May; Bundesliga 22 May; Serie A 29 May; Ligue 1 5 June; Benelux 7 June; Liga BBVA 12 June; "EASFC TOTS" best-of 21–23 June.
- **[S]** TOTS cards gain about 3 to 6 rating; a bronze is capped at 64 and a silver at 74. [FT-TOTSX]
- **[S]** Examples: EASFC TOTS had Messi 97, Ronaldo 96, Ibrahimović 94, Ribéry 94, Bale 93, van Persie 93 [FT-ETOTS]; Rio Ferdinand TOTS 83→88 [BLEACH-PL snippet].

---

## 6. Stats tracked

### Per club
- **[S]** Coins, FIFA Points, club name, badge, EST date. [FT-WEBAPP]
- **[S] (snippet)** Win / draw / loss record and total trophies; the four leaderboard values. [GF-GUIDE]
- **[C]** Division titles and a trophy cabinet. [MAN] [retailer listing snippet]
- **[S]** DNF modifier; EST "founder" title for first players. [FT-CALC] [FT-WEBAPP]
- Our client's own `UserInfo` also carries online/offline division, won/draw/loss, trophies, bid tokens, reliability (reverse engineering, not web).

### Per card
- **[S] (snippet)** Active squad "Player Stats": overall rating, games played, goals, yellow and red cards. [GF-GUIDE]
- Contracts, fitness, morale, injury, suspension, preferred position and formation (sections above).
- **[U]** Assists, lifetime stats, previous owners, average sale price: not found.

---

## Could not find
1. Starter pack: silver count, position and nation mix, rare mix, manager tier, number of contract cards.
2. Starter kits, badge, stadium, ball and other consumables.
3. Starting coins settled by a second independent source (0 vs 500).
4. Anything about the charity match or practice auction, and the captain's fate after the intro.
5. Exact returning-player packs by FUT 12 history.
6. Full pack list with prices and contents (premium bronze, silver, premium silver, rare packs).
7. Market maximum price, full duration list.
8. Injury durations, suspension rules, fitness drain per match, morale change rules, contract use in friendlies.
9. Friendlies in FUT 13.
10. Record Breaker release date; meaning of purple in FIFA 13; upgrade card lists.
11. Complete season prize tables for every division.

---

## What this means for the server

### New-club step: settled by research
| Decision | Value | Strength |
|---|---|---|
| The starter squad is separate from the captain intro squad | yes | manual + two guides |
| Player tier | **bronze (≤64)** | Confirmed |
| Player count | **22** | official manual |
| League/nation | mixed, "from various leagues around the world" | official manual |
| Manager | **1** | official manual |
| Contracts on each player | **7** | Confirmed |
| Contract consumables | "some" (count unknown) | official manual |
| Returning-player and edition packs | separate `bonusPacks`, not part of the squad | Confirmed that they existed |

### New-club step: still open (project choices, not research findings)
1. **Coins.** 0 or 500 are the only sourced values. **No source supports 5,000.** Suggestion: 500, which is sourced and buys one 400-coin bronze pack. Anything higher is a deliberate project rule.
2. **FIFA Points.** The original gave none for free. 100,000 is purely the "free points" project rule.
3. **Silver players.** Default to none (bronze only).
4. **Position mix.** Not documented. The server must fill all 11 positions of the starting formation, including a goalkeeper (an empty ST slot already crashed a match), plus bench cover with at least a second goalkeeper.
5. **The 23rd slot.** A squad holds 23 and the manual says 22 players, so one reserve slot stays empty unless the client says otherwise. Check that an empty reserve slot is safe.
6. **Kits, badge, stadium, ball.** Not documented, but the club needs active ones. Suggested: bronze home and away kit, a bronze badge, one low-value stadium (our DB has 8 below 65) and one ball (all are value 70).
7. **Manager.** Tier not documented; bronze matches the squad.
8. **Captain.** No evidence he is kept. Leave him out unless the client's post-intro screens expect him.
9. **`useFut1Data`** in `POST ut/game/fifa13/user` is probably the "carry over my previous club" choice. This is an inference; verify in the client.

### Later steps this settles
- Default capacities: trade pile 30, watch list 30, consumables 50, squads 15 (matches the observed `maximumTradePileSize` 30). Which pile-size key (2, 3, 4) is which still needs the client.
- Tier bands and discard values can be generated from the formulas in section 2.
- Store: bronze 400, gold 5,000 / 100 FP (12 items, 1 rare), premium gold 7,500 / 150 FP. Other pack prices must be chosen by the project.
- Match rewards: use the completion + skill formula in section 3; first check whether the client computes the amount or expects the server to.
- Live content: all specials can be offered as a dated rotation (original schedule above) or all at once, which suits the "all cards including TOTY" goal. Check which in-form versions exist in the player's card database.
- Manager Tasks and Catalogue upgrades are optional later features.

---

## Sources

| Tag | URL |
|---|---|
| MAN | http://akamai.cdn.ea.com/eadownloads/u/f/manuals/GAME-FIFA13/FIFA13pcwinMANOLeWW_FINAL.pdf |
| EAMD | https://www.ea.com/news/fifa13-matchday-announcement-01 |
| EAFD | https://www.ea.com/news/fifa-13-features-and-details-01 |
| EA-UE | https://www.ea.com/en-gb/news/fifa-13-ultimate-edition |
| PCG | https://www.pcgames.de/FIFA-13-Spiel-23265/Tipps/FIFA-13-Ultimate-Team-Tipps-fuer-Einsteiger-mit-Teamchemie-Vertraege-und-mehr-1068584/ (pages /2/ to /4/ too) |
| PSI | https://www.playstationinfo.de/2012/10/05/fifa-13-review-seite-2/ |
| JPS | https://www.justpushstart.com/2012/10/a-traders-guide-to-fifa-13-ultimateteam/ |
| JPS-WEB | https://www.justpushstart.com/2012/09/fifa-13-ultimate-team-web-app-now-live/ |
| GRX | https://gameranx.com/updates/id/8910/article/fifa-13-ultimate-team-new-features-detailed/ |
| ENUK | https://esports-news.co.uk/2012/08/18/fifa-13-changes-ultimate-team/ |
| BR | https://bleacherreport.com/articles/1380503-fifa-13-ultimate-team-tips-to-give-you-an-advantage |
| BLEACH-PL | https://bleacherreport.com/articles/1640627-fifa-13-ultimate-team-premier-league-team-of-the-season-cards-revealed |
| BLEACH | https://bleacherreport.com/articles/1632995-fifa-13-ultimate-team-most-consistent-team-of-the-season-cards-revealed |
| VG | https://www.videogamer.com/news/fifa-13-what-are-fifa-points/ |
| GF-BUILDER | https://gamefaqs.gamespot.com/boards/664911-fifa-soccer-13/64059286 |
| GF-WEBAPP | https://gamefaqs.gamespot.com/boards/664911-fifa-soccer-13/63950485 |
| GF-GUIDE | https://gamefaqs.gamespot.com/xbox360/664911-fifa-soccer-13/faqs/67215?page=1 |
| PSTR | https://www.playstationtrophies.org/game/fifa-13/trophy/53354-pack-king.html |
| PSTR-HH | https://www.playstationtrophies.org/forum/topic/166238-happy-hour-is-now/ |
| BLOG | http://fifa13ultimateteam2013.blogspot.com/2013/ |
| WEFUT | https://wefut.com/player/13/11065/lionel-messi |
| FUTWIZ | https://www.futwiz.com/fifa13/all-totws |
| FT-START | https://fifauteam.com/how-to-start-fifa-13-ultimate-team/ |
| FT-WEBAPP | https://www.fifauteam.com/fut-13-web-app-complete-guide/ |
| FT-TASKS | https://fifauteam.com/fifa-13-ultimate-team-manager-tasks/ |
| FT-UE | https://fifauteam.com/coins-fifa-13-ultimate-edition/ |
| FT-COL | https://fifauteam.com/?p=938 |
| FT-CONS | https://fifauteam.com/consumables-guide-fifa-13-ultimate-team/ |
| FT-STAFF | https://fifauteam.com/fifa-13-ultimate-team-staff-guide/ |
| FT-QS | https://www.fifauteam.com/fifa-13-ultimate-team-quick-sell-values/ |
| FT-CHEM | https://fifauteam.com/chemistry-guide-fifa-13-ultimate-team/ |
| FT-CHEM2 | https://fifauteam.com/?p=5180 |
| FT-POS | https://fifauteam.com/fut-13-chemistry-positions/ |
| FT-INJ | https://fifauteam.com/?p=1840 or https://fifauteam.com/?p=5241 |
| FT-CALC | https://fifauteam.com/fifa-13-ultimate-team-coins-calculator/ |
| FT-TOTWC | https://www.fifauteam.com/fut-13-coins-totw-challenge/ |
| FT-CAT | https://www.fifauteam.com/easfc-catalogue-guide-fifa-13-ultimate-team/ |
| FT-CATC | https://fifauteam.com/how-to-get-fut-13-coins-on-easfc-catalogue/ |
| FT-GIFT | https://www.fifauteam.com/receive-fifa-13-ultimate-team-coins-gift/ |
| FT-FP | https://fifauteam.com/fifa-points-in-fifa-13-ultimate-team/ |
| FT-PACKS | https://www.fifauteam.com/how-to-earn-fifa-13-ultimate-team-coins-with-packs/ |
| FT-TRADE | https://fifauteam.com/trading-guide-fifa-13-ultimate-team/ |
| FT-EXP | https://fifauteam.com/expensive-fifa-13-ultimate-team-cards/ |
| FT-PRIZE | https://fifauteam.com/?p=2111 |
| FT-TOUR | https://www.fifauteam.com/earning-fut-13-coins-tournaments-seasons/ |
| FT-TOTW | https://www.fifauteam.com/fifa-13-ultimate-team-totw/ |
| FT-TOTY | https://fifauteam.com/?p=2545 |
| FT-MOTM | https://fifauteam.com/?p=2586 |
| FT-TOTSX | https://www.fifauteam.com/tots-fifa-13-ultimate-team-explained/ |
| FT-ETOTS | https://www.fifauteam.com/fut-13-easfc-tots/ |
| FT-TRJ | https://fifauteam.com/?p=2558 |
| FT-TRA | https://fifauteam.com/?p=3353 |
| FT-TRS | https://fifauteam.com/?p=4973 |
