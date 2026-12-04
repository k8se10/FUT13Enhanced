# FUT13Enhanced loader (`loader/`)

A 32-bit `dinput8.dll` placed beside `fifa13.exe`. The game loads
`dinput8.dll` by name and Windows looks in the exe's folder first; every
DirectInput export is passed on to the system's copy. Build: `loader\build.cmd`
(Visual Studio C++ tools). Test without the game:
`loader\build\test.exe "<game>\data\loc\locale.big"` from `loader\build`.
Log: `fut13enhanced.log` beside the exe. Not yet seen live.

## The text (from a memory dump, 2026-12-03)

`data\loc\locale.big` holds `data/loc/eng_us.db`, a t3db table
`LanguageStrings`: 34,429 records of `{i32 text offset, u32 key hash, i32 key
offset, 0}`, then a block: a Huffman tree (nodes of `{child0, leaf0, child1,
leaf1}`) followed by the strings. Offsets are from the block. A text starts
with a big-endian `u16` length, a key with a `u8` length.

In memory the record array is whole and unchanged, the block is there as it is
in the file (twice; a handful of bytes differ), and a table object holds
`{records*, block*}` side by side. Plain text is nowhere: strings are
decompressed when wanted.

So the loader:

1. reads the same table from the player's `locale.big`;
2. finds the record array and block by content, in private memory only;
3. writes each changed string over the old one where it fits;
4. otherwise puts it in memory allocated above the block and points the
   record's text offset at it (needs the `{records*, block*}` pair).

Step 4 assumes the game reads a string at `block + offset` with no bounds
check. That is what the file layout implies; it is not yet confirmed live.

## What changes (`loader/messages.h`)

Seven whole messages (server unreachable, connection lost, not available yet)
and every "EA ... server(s)" and "Origin" name: 158 strings of `eng_us`.
Other languages are left alone.

## First live run (2026-12-04)

The DLL loaded and read the file, but found nothing to change. Read-only
inspection of the running game showed why: the records are exactly as in the
file, and the table object points at a block that matches up to the end of the
last string (`0x1F9667` of `0x1F966C` for `eng_us`); the 5 bytes after it
differ. The loader had compared the block's last 64 bytes. It now takes the
block to end with its last string, and the test's stand-in differs after it as
the game's copy does.

## Ball Points (2026-12-04, approved by the user: memory only)

- The store's balance getter is CardsDLL `+0x2AFF0` (thiscall, int64 in
  `edx:eax`): it asks Origin and without it reports 0. It caches in the store
  object at `+0x198`; the purchase check (`+0x2AEE0`) reads that cache
  directly. The header bar (`POINTS_BALANCE`, `+0xA3190`) calls the getter.
- The server's `points` currency is already held by `FutDataManager`
  (pointer at `+0x1AEE54`) at `+0xC5C`; coins are at `+0xC58`.
- `points.c` waits for `CardsDLLzf.dll`, checks the getter's first 15 bytes,
  writes a 5-byte jump to its own getter, and every 250 ms writes the balance
  into the store object (pointer at `+0x1A97B4`). Anything unexpected is
  logged and nothing is changed.
- Pay-with-points purchases already reach the server
  (`"currency":"POINTS"`, seen live 2026-12-03).

## Ball Points icon (2026-12-04)

- Copies of the icon in `cards0.big` screens: `playeridentity:22` (32x32
  DXT5), `purchaseoptionspopup:6` (128x128 DXT5), `cardstoreitem:30` (32x32
  A8R8G8B8). Screen archives are chunkzip-compressed, so they can't be changed
  on the way in.
- The game draws with Direct3D 9. `icon.c` finds `SetTexture` through a
  throwaway device and detours it; a texture of matching size whose top level
  matches the FNV-1a fingerprint is recoloured once (marked with private data).
- The stand-in test passes on this machine. Not yet seen: that the game's
  textures keep the file's bytes and are in a pool that can be locked. The log
  says "Ball Points icon tinted (...)" for each one, or that one can't be read.

## Ball Points introduction popup (2026-12-04)

- The hub shows one `gStdPopup` with a Continue button when
  `CardsGetLastUserReliability` reports `PREVIOUS_MATCH_UNFINISHED`, then the
  game clears the flag. It is set by user info's
  `reliability.matchUnfinishedTime` being nonzero (parser `0x1005AA50`).
- The server sends 1 (user info and the club creation reply) until the hub has
  been loaded once; the loader replaces `FUT_LeftPreviousMatch` with the
  introduction. The real left-match warning is never used by this server.
- Not used: the `FUT_TUT_*` tutorial popups. Theirs is picture content from
  `FUTDYNAMICMESSAGES_TUTORIAL_MSG_URL` (`0|count|file|x|y|`), with no text.

## The game loads its text again (found live, 2026-12-04)

- The loader changed the table 10 s after start. By the time FUT was open that
  copy had been freed and a new one loaded, byte for byte the file's, so every
  changed string showed its original wording. Read with a query-and-read
  process handle; nothing written, no debugger.
- The loader now remembers one rewritten record per copy and checks it every
  250 ms. When it no longer holds, it searches again (every 500 ms for 10 s,
  then every 2 s); while it holds, every 5 s for a second copy. Room for moved
  strings is reused, as every pass writes the same bytes.
