# Known Issues

| # | Title | Status |
|---|---|---|
| 1 | FUT mode cannot connect: EA servers are offline | Investigating |

---

## Issue #1 — FUT mode cannot connect: EA servers are offline
**Status:** Investigating

EA shut down FIFA 13's online services. FUT needs the Blaze redirector, a Blaze server and the FUT web backend.

### 2026-12-03 — Round 1
- Endpoints found by static string scan (see `CLAUDE.md` §1).
- Hosts redirect + `server/listener.py` set up to capture the game's first traffic. Waiting on the first live capture: SSL vs plain, and the first Blaze packet.
