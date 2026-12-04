# FUT13SP loader (`loader/`)

A 32-bit `dinput8.dll` placed beside `fifa13.exe`. The game loads
`dinput8.dll` by name and Windows looks in the exe's folder first; every
DirectInput export is passed on to the system's copy. Build: `loader\build.cmd`
(Visual Studio C++ tools). Test without the game:
`loader\build\test.exe "<game>\data\loc\locale.big"` from `loader\build`.
Log: `fut13sp.log` beside the exe. Not yet seen live.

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
