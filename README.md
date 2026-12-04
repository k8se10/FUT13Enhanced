<div align="center">

# ⚽ FUT13Enhanced

### FIFA 13 Ultimate Team on PC, playable again, and built to grow

[![Build](https://github.com/k8se10/FUT13Enhanced/actions/workflows/build.yml/badge.svg)](https://github.com/k8se10/FUT13Enhanced/actions/workflows/build.yml)
[![Last commit](https://img.shields.io/github/last-commit/k8se10/FUT13Enhanced)](https://github.com/k8se10/FUT13Enhanced/commits/main)
[![Status](https://img.shields.io/badge/status-pre--alpha-orange)](#status)
[![License](https://img.shields.io/badge/license-custom%20(free%2C%20no%20resale)-blue)](LICENSE)
[![Support on Ko-fi](https://img.shields.io/badge/support-ko--fi-FF5E5B?logo=ko-fi&logoColor=white)](https://ko-fi.com/officialk8)

</div>

## About

EA shut down FIFA 13's online services, and Ultimate Team went with them.
FUT13Enhanced brings it back, running entirely on your own PC: a local server
stands in for EA's redirector, Blaze server and FUT web service, and a small DLL
makes the few changes inside the game that a server can't. It is **single player
for now**; multiplayer is planned.

It is also the base for a longer goal: a mod platform built on top of FIFA 13,
with its own modes, rules, card sets and UI.

FUT13Enhanced ships **only this project's own code and content**. You supply your
own copy of FIFA 13. Card data is read from your install while the server runs.

> [!WARNING]
> **Pre-alpha.** Much of what is listed below has been built and unit-tested but
> not yet confirmed in the game. There is no release yet, and setup is manual.

## Status

"Seen in game" means it has worked in a real session. "Built" means the code and
tests exist but nobody has confirmed it in the game.

| Area | What it does | State |
|---|---|---|
| Sign-in | Redirector (SSLv3) and Blaze login against the local server | Seen in game |
| Ultimate Team entry | Captain pick, club creation, main hub | Seen in game |
| Store and packs | FIFA 13's pack line-up, weighted odds, duplicates | Opening packs seen in game; newer packs and odds built |
| Special cards | In-forms, TOTS, TOTY and more, from a list on your PC | Built |
| Squads and club | Saved squads, search and filters, consumables, contracts and fitness | Partly seen in game |
| Transfer market | Search, bid, Buy Now and listing, with simulated traders | Built |
| Matches | Coins, record, contracts, fitness and injuries | Built; some match types still show errors |
| Single-player Seasons and cups | Divisions, promotion and prizes | Built; tournaments not yet reliable |
| Team of the Week challenge | A rotating challenge club | Built |
| Ball Points | A free second currency that replaces FIFA Points. Nothing is sold | Built |
| Loader (`dinput8.dll`) | FUT13Enhanced wording in the game, Ball Points display | Wording seen in game; the rest built |
| Online modes and multiplayer | Planned | Not available yet |

Details, open problems and their history are in
[`re_notes/known_issues.md`](re_notes/known_issues.md). Changes are in
[`PATCHNOTES.md`](PATCHNOTES.md).

## Installation

There is no packaged release yet, so this builds from source. The aim is a
single drag-and-drop DLL beside `fifa13.exe` with no hosts edit and no separate
program; it isn't there yet.

**You need**

- Your own copy of FIFA 13 for PC
- Windows
- [Rust](https://rustup.rs/) with the `stable-x86_64-pc-windows-msvc` toolchain
- Visual Studio with the C++ tools (for the loader)
- Python 3 (only to import special cards)

**1. Get the source**

```powershell
git clone https://github.com/k8se10/FUT13Enhanced.git
cd FUT13Enhanced
```

**2. Point EA's hostnames at your PC.** Back up your hosts file, then run this
from an elevated PowerShell. It adds one marked block, and `-Action remove`
takes it out again.

```powershell
.\tools\hosts_redirect.ps1 -Action add
```

**3. Run the server.** It listens on `127.0.0.1` only, on ports 80, 10041 and
42127. If your game is not in `D:\FIFA 13\Game`, say where it is first.

```powershell
$env:FIFA13_GAME_DIR = "C:\path\to\FIFA 13\Game"
cd server\blaze
cargo run --release
```

**4. Install the loader** with the game closed. If a `dinput8.dll` is already in
the game folder, it belongs to something else; don't overwrite it.

```powershell
.\loader\build.cmd
Copy-Item .\loader\build\dinput8.dll "C:\path\to\FIFA 13\Game\"
```

**5. Start FIFA 13** and enter Ultimate Team while the server is running.

**To uninstall:** delete `dinput8.dll` and `fut13enhanced.log` from the game folder,
and run the hosts script with `-Action remove`.

### Your saved club

The club lives in `server/data/`. Deleting the club in the game deletes it; a
timestamped copy is left beside it, which the game never reads.

### Special cards (optional)

The server adds special versions of players from `server/data/specials.txt`,
which is yours and is not part of this repository.
`python -I tools/import_specials.py <spreadsheet.zip>` builds it from a card
spreadsheet you supply.

## How it works

```
fifa13.exe ──hosts──▶ redirector :42127 (SSLv3)
                      Blaze server :10041
                      FUT web API  :80       ◀── reads card data from your install
fifa13.exe ◀── dinput8.dll (in-memory wording and Ball Points changes)
```

- The server is written in Rust and logs every request it receives and every
  reply it sends to `server/logs/`.
- The loader is written in C. It forwards DirectInput to Windows and changes
  only the running game's memory. No game file is modified.
- Reply formats come from static reverse engineering, recorded in
  [`re_notes/`](re_notes/).

## Repository structure

| Path | Contents |
|---|---|
| [`server/`](server/) | The local server (`blaze/`) and a traffic recorder |
| [`loader/`](loader/) | The `dinput8.dll` and its test |
| [`tools/`](tools/) | Hosts redirect, card import and reverse-engineering scripts. The scripts in `tools/re/` are developer tools and expect the author's folder layout |
| [`re_notes/`](re_notes/) | Protocol, web API, client behaviour and known issues |

## Roadmap

- Finish and confirm the single-player Ultimate Team modes
- Ship as one drag-and-drop DLL
- Bot players that take part in the transfer market on the same terms as you
- A mod platform on top of FIFA 13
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
