# Code Standards

The bar every change is held to, whether it was written by hand or with AI
assistance.

## Production-ready only

- No placeholder replies and no half-finished work presented as done.
- A server reply is **done** when the real game accepts it. Until then it is
  labelled built or untested, in the patch notes and the notes.

## Never send null or empty

FIFA 13's client looks server data up by id and dereferences the result without
checking it, so an empty reply is a crash waiting to happen.

- Every known command gets a fully populated reply, built from the class the
  game decodes it with (`tools/re/classmap.txt`, `re_notes/fut_web_api.md`).
- Confirm a value's type from the game before sending it. A wrong type is worse
  than a gap.
- Never redefine data the client creates itself.
- The client has fixed capacities: over-filling crashes just as gaps do.

The empty-reply fallback exists only to reveal unknown commands.

## Log everything

The server logs what it receives and what it sends. Silent failure is not
acceptable.

## Never ship what isn't ours

- No EA files, card art, databases or localisation text, in full or extracted.
  Read them from the player's install at run time.
- No crack or DRM component, and no analysis of or workaround for one.
- No personal data: logs, saves, memory dumps and downloaded card lists stay
  out of the repository.

## The loader

- Change the game's memory only. Never write to a game file.
- Check the expected bytes before patching; if they differ, change nothing and
  say so in the log.
- A failure inside the loader must never take the game down.
- The server runs in the game's 32-bit process: keep its memory and threads
  small, write saves so that a game crash can't truncate them, and never let a
  panic cross into the game.

## Record findings

Protocol, endpoint and offset findings go in `re_notes/`, which is the source of
truth. Open problems go in `re_notes/known_issues.md`, each starting with a
**Status** line.
