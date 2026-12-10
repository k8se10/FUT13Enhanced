<div align="center">

# ⚽ FUT13Enhanced

### FIFA 13 Ultimate Team on PC, playable again, and built to grow

[![Build](https://github.com/k8se10/FUT13Enhanced/actions/workflows/build.yml/badge.svg)](https://github.com/k8se10/FUT13Enhanced/actions/workflows/build.yml)
[![Last commit](https://img.shields.io/github/last-commit/k8se10/FUT13Enhanced)](https://github.com/k8se10/FUT13Enhanced/commits/main)
[![Status](https://img.shields.io/badge/status-pre--alpha-orange)](#status)
[![License](https://img.shields.io/badge/license-custom%20(free%2C%20no%20resale)-blue)](LICENSE)
[![Support on Ko-fi](https://img.shields.io/badge/support-ko--fi-FF5E5B?logo=ko-fi&logoColor=white)](https://ko-fi.com/officialk8)

</div>

> [!NOTE]
> **Development hiatus: 4 days (ETA about 2026-12-14).** The maintainer is taking a short break from this project, so
> commits and replies will be quiet until then. Nothing is wrong with the project.

## About

EA shut down FIFA 13's online services, and Ultimate Team went with them.
FUT13Enhanced brings it back, running entirely on your own PC: a local server
stands in for EA's redirector, Blaze server and FUT web service, and a small DLL
makes the few changes inside the game that a server can't. It is **single player
for now**; multiplayer is planned.

It is also the base for a longer goal: a mod platform built on top of FIFA 13,
with its own modes, rules, card sets and UI. The first big mode planned is
**FUCM (FIFA Ultimate Career Mode)**, which brings Ultimate Team cards into
Career Mode (see the [roadmap](#roadmap)).

FUT13Enhanced ships **only this project's own code and content**. You supply your
own copy of FIFA 13. Card data is read from your install while the server runs.

> [!WARNING]
> **Pre-alpha.** Much of what is listed below has been built and unit-tested but
> not yet confirmed in the game. There is no release yet: you build the DLL yourself.

## Status

"Seen in game" means it has worked in a real session. "Built" means the code and
tests exist but nobody has confirmed it in the game.

| Area | What it does | State |
|---|---|---|
| Sign-in | Redirector (SSLv3) and Blaze login against the local server | Seen in game |
| Ultimate Team entry | Captain pick, club creation, main hub | Seen in game |
| Store and packs | FIFA 13's pack line-up, weighted odds, duplicates | Opening packs seen in game; newer packs and odds built |
| Special cards | In-forms, TOTS, TOTY and more, from a list on your PC | Built |
| Squads and club | Saved squads, search and filters, consumables, contracts, fitness, training, position and formation cards, staff bonuses, active ball, kit, badge and stadium | Partly seen in game |
| Transfer market | Search, bid, Buy Now and listing for players and club items, with simulated traders. Prices follow what FUT 13 buyers paid and adjust slowly to your own trades | Built |
| Matches | Coins, record, contracts, fitness and injuries | Built; some match types still show errors |
| Single-player Seasons and cups | Divisions, promotion and prizes | Built; tournaments not yet reliable |
| Team of the Week challenge | A rotating challenge club | Built |
| Ball Points | A free second currency that replaces FIFA Points. Nothing is sold | Built |
| The DLL (`dinput8.dll`) | FUT13Enhanced wording in the game and Ball Points display | Seen in game |
| One-file install | The server inside the DLL, with no hosts edit | Built; not yet confirmed in game |
| Online modes and multiplayer | Planned | Not available yet |

Details, open problems and their history are in
[`re_notes/known_issues.md`](re_notes/known_issues.md). Changes are in
[`PATCHNOTES.md`](PATCHNOTES.md).

## Installation

The whole mod, server included, is one `dinput8.dll` placed beside
`fifa13.exe`. There is no packaged release yet, so you build it first.

**To build you need**

- Your own copy of FIFA 13 for PC, on Windows
- [Rust](https://rustup.rs/), installed through rustup
- Visual Studio with the C++ tools
- Python 3 (only to import special cards)

```powershell
git clone https://github.com/k8se10/FUT13Enhanced.git
cd FUT13Enhanced
.\loader\build.cmd
```

**To install**, with the game closed, copy the DLL into the game folder. If a
`dinput8.dll` is already there, it belongs to something else; don't overwrite it.

```powershell
Copy-Item .\loader\build\dinput8.dll "C:\path\to\FIFA 13\Game\"
```

**Then start FIFA 13.** The server runs inside the game: there is nothing else
to start, no hosts file to edit and no administrator rights needed. It listens
on `127.0.0.1` only, on ports 80, 10041 and 42127.

**If Ultimate Team can't connect,** look in
`%APPDATA%\FUT13Enhanced\logs\`. Another program using one of those ports
(a local web server on port 80, say) is reported there.

**To uninstall:** delete `dinput8.dll` from the game folder, and
`%APPDATA%\FUT13Enhanced` if you also want your club and logs gone.

If you set this up before the server moved into the DLL: copy the files in
`server\data\` to `%APPDATA%\FUT13Enhanced\data\`, and remove the hosts
entries with `.\tools\hosts_redirect.ps1 -Action remove` from an elevated
PowerShell.

### Your saved club

The club lives in `%APPDATA%\FUT13Enhanced\data\`. Deleting the club in the
game deletes it; a timestamped copy is left beside it, which the game never
reads.

### Special cards (optional)

The server adds special versions of players (in-forms, TOTW, TOTY and so on)
from `%APPDATA%\FUT13Enhanced\data\specials.txt`.

**FUT13Enhanced does not provide this card data.** It is not in this repository
and never will be. You get it yourself, from an archive of FUT 13 card data or
from your own game, and the file stays yours. Without it the game runs
normally with ordinary cards only.

`python -I tools/import_specials.py <spreadsheet.zip>` builds the file from a
FUT 13 card spreadsheet you supply. The archive must hold
`Players/Players/Fifa13.csv` and `GKs/GKs/FifA13gk.csv` (name, rating,
position, card type, nation, the six card numbers).

## How it works

```
fifa13.exe
  └─ dinput8.dll (FUT13Enhanced)
       ├─ the server:  redirector :42127 (SSLv3)
       │               Blaze server :10041
       │               FUT web API :80      ◀── reads card data from your install
       ├─ EA's server names ──▶ 127.0.0.1
       └─ in-memory wording and Ball Points changes
```

- The server is written in Rust, built as a 32-bit library inside the DLL, and
  logs every request it receives and every reply it sends to
  `%APPDATA%\FUT13Enhanced\logs\`. `cargo run --release` in `server\blaze` runs
  the same server by itself, for development.
- The loader is written in C. It forwards DirectInput to Windows and changes
  only the running game's memory. No game file is modified.
- Reply formats come from static reverse engineering, recorded in
  [`re_notes/`](re_notes/).

## Repository structure

| Path | Contents |
|---|---|
| [`server/`](server/) | The local server (`blaze/`) and a traffic recorder |
| [`loader/`](loader/) | The `dinput8.dll` that holds it, and its test |
| [`tools/`](tools/) | Hosts redirect, card import and reverse-engineering scripts. The scripts in `tools/re/` are developer tools and expect the author's folder layout |
| [`re_notes/`](re_notes/) | Protocol, web API, client behaviour, market prices, Career Mode research and known issues |

## Roadmap

- Finish and confirm the single-player Ultimate Team modes
- Package releases, so nobody has to build the DLL
- **AI Players** who play Ultimate Team like any other player and keep the
  transfer market alive. Each AI Player has its own club, plays matches with
  the game's AI in control and earns coins by the same reward rules. It gets
  its cards only the normal way and follows the same market rules (prices,
  tax, auction durations, never bidding more than it has). The one difference:
  an AI Player never gets anything free, and pays coins for every pack.
- A mod platform on top of FIFA 13
- **FUCM (FIFA Ultimate Career Mode)**: a hybrid of Ultimate Team and Career
  Mode, with its own menu entry beside Career. Nothing is built yet.
  - **Cards:** every player is a UT-style card (gold, silver or bronze by
    rating, rare as FUT 13 marks it), shown in your lineup. Players come only
    through career transfers, loans and youth: no packs or coins. Each new
    signing or special card is revealed with the pack animation.
  - **Special cards from the career's own awards:** in-forms from the Team of
    the Week, Player of the Month, Team of the Season (the league's best team),
    FUCM's own Team of the Year, and Record Breakers for club and league
    records. Each gives a temporary boost that changes only the player's match
    attributes and card, never his wages or value.
  - **Long-term growth:** each special card (up to five per player) also
    permanently raises a few stats, by more for lower-rated players, and raises
    potential, on top of the game's own development.
  - **Chemistry:** starts like UT (club, league, nation, position) and grows as
    players play together; links fade slowly once they stop.
  - **Everyone takes part:** CPU clubs' players get special cards and
    chemistry too, in both Manager and Player Career.
  - **Training and youth:** weekly drill plans and playable drills, limited by
    fatigue, age, potential and coaches hired with the club budget (FUT 13
    staff cards). Youth reveals show a player's potential card, with a range
    that narrows as he develops.
  - **Research status:** FIFA 13's Career Mode is being mapped
    ([`re_notes/career_mode.md`](re_notes/career_mode.md)). Found so far: where
    the loader can add career scripts and native functions, how career reads and
    writes its database (for permanent stat rises), and where a match takes
    each player's attributes (for temporary boosts). How chemistry reaches a
    match is being traced.
- Later: multiplayer, and the original FIFA 09 Ultimate Team

## Legal

FUT13Enhanced is an unofficial, free fan project. It is **not affiliated with,
endorsed by or sponsored by** Electronic Arts, FIFA or any of their partners.
FIFA 13, Ultimate Team and all related names and content belong to their owners.

This repository contains no game files, no card art, no game database and no
crack or DRM component, and the project will not add or help with any of those.

## Contributing

See [`CONTRIBUTING.md`](CONTRIBUTING.md), [`CODE_STANDARDS.md`](CODE_STANDARDS.md),
[`SECURITY.md`](SECURITY.md) and the [Code of Conduct](CODE_OF_CONDUCT.md).

## Credits

- [`blaze-ssl-async`](https://crates.io/crates/blaze-ssl-async) (MIT), from the
  Pocket Relay project, for the SSLv3 connection the game expects
- [`tokio`](https://tokio.rs/) (MIT) and
  [`miniz_oxide`](https://crates.io/crates/miniz_oxide) (MIT/Zlib/Apache-2.0)

## Support this project

Built in spare time and free for everyone: no ads, no paywalls, nothing sold. A
donation is optional and appreciated.

[![Support on Ko-fi](https://img.shields.io/badge/support-ko--fi-FF5E5B?logo=ko-fi&logoColor=white)](https://ko-fi.com/officialk8)

## License

Custom permissive license, see [`LICENSE`](LICENSE): free to use, modify and
fork, and never to be sold or charged for. Because of that limit it is not an
OSI "open source" license. It grants no rights to FIFA 13 or anything else owned
by EA.
