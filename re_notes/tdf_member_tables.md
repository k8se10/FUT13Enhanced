# TDF member tables in fifa13.exe (static analysis)

## Format (confirmed 2026-12-03)
BlazeSDK's TDF member definitions sit in plain `.rdata`, roughly file offsets `0x02B6xxxx`–`0x02C7xxxx` (VA = file offset + `0x401400` in `.rdata`). Each entry:
- **`u32 tag`:** the 3-byte TDF tag `<< 8`. The low byte is `0x00`, or `0x01` on the first member of some classes.
- **`u32 info`:** `member offset << 16 | category << 8 | type id`.
- **Default data**, depending on type. Strings carry a default-string pointer plus a max length (16 bytes total). Ints and structs carry one word (12 bytes). Some flag and variable types have none (8 bytes). The u64 type carries 8 bytes (16 total).

Members within a class are sorted by tag. `tools/re/tdfclasses.py` extracts every class (1073 found) into `tools/re/classes.txt`.

**Type ids seen:** `00` map, `01` list, `04` string, `06` variable, `07` bitfield/flags, `08` blob, `09` union, `0A` struct, `0B`/`0C`/`10`/`11` enums, `0E` u8, `0F` bool, `13` u16, `14` i32 or float, `15` i32, `16` i64, `17` u64/i64, `18` u64 (BlazeId).

## Why the on-disk scan is only partial
`.text` is encrypted on disk (there's an extra protector section, `.zKhaisn`). Command/notification name tables and the code that links a class name to its member table can't be read statically. Class names exist as `Blaze::X` strings and `X_CLONE_` strings (881), but the only references to them are in encrypted code. Next step: offline analysis of a memory dump taken while the game is stalled (`tools/re/dump_on_stall.py`).

## Classes identified by matching field sets
| Class (inferred) | File offset | Fields |
|---|---|---|
| PreAuthResponse | 02C63650 | ASRC CIDS CONF EEFA:u8 ESRC INST MINR:u8 NASP PILD PLAT QOSS RSRC SVER |
| PreAuthRequest | 02C6362C | CDAT CINF FCCR (matches the live capture) |
| LoginResponse | 02C5C9E8 | ANON:bool NTOS:bool PCTK PLST:list SKEY SPAM:bool UID:i64 UNDR:bool |
| SessionInfo (loginPersona reply) | 02C5C7C0 | BUID:u64 FRST:bool KEY LLOG:i64 MAIL PDTL:struct UID:i64 |
| CreatePersonaRequest | 02C5CC08 | ORIG:u8 PASS PNAM (matches capture) |
| LoginPersonaRequest | 02C5CC60 | PNAM (matches capture) |
| PersonaDetails (likely) | 02C5CC70 | DSNM PID:i64 |
| Full login reply (express/origin login, likely) | 02C5CB68 | AGUP ANON NTOS PCTK SESS:struct SPAM UNDR |
| UserSessionExtendedData | 02C5ECC8 | ADDR:union BPS CMAP:map CTY CVAR:variable DMAP:map HWFG:flags PSLM:list QDAT:struct UATT:u64 ULST:list |
| UserSessionExtendedDataUpdate | 02C5ED50 | DATA:struct SUBS:bool USID:u64 |
| NotifyUserAdded | 02C5ED78 | DATA:struct USER:struct |
| UserIdentification | 02C5E9D8 | AID:i64 ALOC:i32 EXBB:blob EXID:u64 ID:u64 NAME ORIG:u64 |

## UserSessions notification names (string table at file offset 0x02C63EA8)
`UserSessionExtendedDataUpdate, UserSessionDisconnected, UserRemoved, UserAuthenticated, UserAdded, UserUpdated, UserUnauthenticated`. **`UserAuthenticated`** (payload class `UserSessionLoginInfo`) exists in FIFA 13's SDK, and our server doesn't send it yet. That's the leading suspect for the 30s login stall.

## Full class map from a memory dump (2026-12-03) — the authoritative source
`.text` is decrypted in memory. `tools/re/dump_on_stall.py` writes a full-memory minidump (no debugger). `tools/re/mdmp.py` rebuilds the `fifa13.exe` image from it as `dumps/fifa13_mem.bin` (not committed). `tools/re/classmap.py` then maps **every TDF class name to its member table** (871 classes, written to `tools/re/classmap.txt`):
- Every TDF class vtable in `.rdata` has `[1] = 0x01142550` and `[3] = 0x00630070`.
- `[4]` is `mov eax, <short class name>; ret`.
- `[8]` is `mov eax, <member table>; ret`.
- Many member tables live in `.data`, not `.rdata`, which is why the on-disk scan missed classes such as `UserSessionLoginInfo` and `PersonaDetails`.

Use `classmap.txt` instead of the inferred table above whenever the two disagree. Example corrections: `PersonaDetails` = `DSNM LAST:i32 PID:i64 PLAT:enum STAS:enum XREF:u64` (no `XTYP`), and `UserSessionLoginInfo` = `ALOC BUID DSNM FRST KEY LAST LLOG MAIL PID PLAT UID XREF`.

**Disassembly:** `tools/re/disasm.py <va> <count>` (capstone; run without `-I` because capstone lives in user site-packages).
