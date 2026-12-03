"""Map every BlazeSDK TDF class name to its member list, using the decrypted
in-memory image (dumps/fifa13_mem.bin, base 0x400000).

Each TDF class vtable in .rdata has the same shape (found for
UserSessionLoginInfo, 2026-12-03):
    [0] dtor  [1] 0x01142550  [2] ...  [3] 0x00630070
    [4] getClassName()     -> mov eax, <short name>; ret
    [5] getFullClassName() -> mov eax, <"Blaze::..." name>; ret
    [6] 0x00630080 [7] 0x00630090
    [8] getMemberInfo()    -> mov eax, <member table>; ret
The member table format is described in re_notes/tdf_member_tables.md.

Usage: python classmap.py > classmap.txt
       python classmap.py ClassName [ClassName ...]
"""
import struct
import sys

import tdfclasses as T

BASE = 0x400000
IMG = r"D:\FUT 13\dumps\fifa13_mem.bin"
RDATA = (0x02F36000, 0x02F36000 + 0x394200)


def main():
    img = open(IMG, "rb").read()

    def u32(va):
        return struct.unpack_from("<I", img, va - BASE)[0]

    def ret_imm(fn):
        """If fn is `mov eax, imm32; ret`, return imm32."""
        o = fn - BASE
        if 0 <= o < len(img) - 6 and img[o] == 0xB8 and img[o + 5] == 0xC3:
            return struct.unpack_from("<I", img, o + 1)[0]
        return None

    def cstr(va):
        o = va - BASE
        if not 0 <= o < len(img):
            return None
        e = img.find(b"\0", o, o + 120)
        s = img[o:e]
        return s.decode() if len(s) >= 2 and all(32 <= c < 127 for c in s) else None

    found = {}
    for va in range(RDATA[0], RDATA[1] - 40, 4):
        if u32(va + 4) != 0x01142550 or u32(va + 12) != 0x00630070:
            continue
        name = cstr(ret_imm(u32(va + 16)) or 0)
        table = ret_imm(u32(va + 32))
        if not name or not table:
            continue
        classes = T.parse(img, table - BASE, table - BASE + 0x800)
        members = classes[0] if classes and classes[0][0][0] == table - BASE else []
        found.setdefault(name, (table, members))

    want = set(sys.argv[1:])
    for name in sorted(found):
        if want and name not in want:
            continue
        table, members = found[name]
        print(f"{name} @ {table:08X} [{len(members)}] " + " ".join(T.fmt_member(m) for m in members))
    if not want:
        print(f"# {len(found)} classes", file=sys.stderr)


if __name__ == "__main__":
    main()
