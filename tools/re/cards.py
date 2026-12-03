"""Helpers for the FUT DLL (CardsDLLzf.dll), mapped flat by base 0x10000000.

The image is built from the game's own DLL into dumps/cards/cards_img.bin
(gitignored). Usage:
    python cards.py refs <string>        functions referencing a string
    python cards.py dis <hexaddr> [n]    disassemble n instructions
"""
import re
import struct
import sys

from capstone import Cs, CS_ARCH_X86, CS_MODE_32

BASE = 0x10000000
IMG = r"D:\FUT 13\dumps\cards\cards_img.bin"
img = open(IMG, "rb").read()
md = Cs(CS_ARCH_X86, CS_MODE_32)
TEXT = (0x1000, 0x15C000)


def cstr(va):
    o = va - BASE
    if not 0 <= o < len(img):
        return None
    e = img.find(b"\0", o, o + 200)
    s = img[o:e]
    return s.decode() if len(s) >= 2 and all(32 <= c < 127 for c in s) else None


def func_start(va):
    o = va - BASE
    s = img.rfind(b"\xcc\x55\x8b\xec", o - 0x4000, o)
    s2 = img.rfind(b"\xcc\x8b\xff\x55", o - 0x4000, o)
    s = max(s, s2)
    return BASE + s + 1 if s >= 0 else None


def refs(text):
    out = []
    for m in re.finditer(re.escape(text.encode()) + b"\0", img):
        va = BASE + m.start()
        if img[m.start() - 1] != 0:
            continue
        p = struct.pack("<I", va)
        for r in re.finditer(re.escape(p), img[TEXT[0]:TEXT[1]]):
            at = BASE + TEXT[0] + r.start()
            out.append((va, at, func_start(at)))
    return out


def dis(va, n=60):
    o = va - BASE
    for i, ins in enumerate(md.disasm(img[o:o + n * 15], va)):
        if i >= n:
            break
        note = ""
        for v in re.findall(r"0x[0-9a-f]{6,8}", ins.op_str):
            s = cstr(int(v, 16))
            if s:
                note = f"   ; {s!r}"
        print(f"{ins.address:08X}  {ins.mnemonic:7} {ins.op_str}{note}")


if __name__ == "__main__":
    if sys.argv[1] == "refs":
        for s in sys.argv[2:]:
            for va, at, f in refs(s):
                print(f"{s}: str {va:08X} used at {at:08X} in fn {f:08X}" if f else f"{s}: {va:08X} at {at:08X}")
    else:
        dis(int(sys.argv[2], 16), int(sys.argv[3]) if len(sys.argv) > 3 else 60)
