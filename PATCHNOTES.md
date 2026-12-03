# Patch Notes

## Unreleased — Pre-Alpha (2026-12-03) — Project setup and network recon

**Summary:** Project created. Found the EA endpoints FIFA 13 contacts, and added a listener that logs what the game sends when it tries to reach them.

### Groundwork
1. **Endpoint survey.** Static string scan of `fifa13.exe` found the Blaze redirector (`gosredirector.ea.com`), the HTTPS redirector (`gosca.ea.com:44125`) and `peach.online.ea.com`. See `CLAUDE.md` §1.
2. **Recon listener.** `server/listener.py` listens on 42127/44125/80/443 and hex-dumps all incoming traffic to `server/logs/`.
3. **Hosts redirect.** EA endpoints point at `127.0.0.1` through a marked block in the Windows hosts file. `tools/hosts_redirect.ps1 -Action add|remove` (run elevated) adds or undoes it, and the original is backed up to `backups/hosts.orig`.

### Documentation
1. **Project rules.** `CLAUDE.md`/`AGENTS.md` (mirrored), this file, and `re_notes/known_issues.md`.
