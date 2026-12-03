"""Helpers for the FUT DLL (CardsDLLzf.dll), mapped flat by base 0x10000000.

The image is built from the game's own DLL into dumps/cards/cards_img.bin
(gitignored). Usage:
    python cards.py refs <string>        functions referencing a string
    python cards.py dis <hexaddr> [n]    disassemble n instructions
    python cards.py resp <RS4:...Response>  response parser, keys annotated
    python cards.py keys <hexaddr> [n]   disassemble with JSON key names

FUT parses JSON with one sorted key table (KEYS, 559 names). A parser
looks up a key's index (call LOOKUP) and switches on it with chained
`sub eax, N` / `dec eax`; `keys` tracks the running index and names it.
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


KEYS = 0x101890F8
LOOKUP = 0x10055330


def u32(va):
    return struct.unpack_from("<I", img, va - BASE)[0]


def keyname(i):
    return cstr(u32(KEYS + 4 * i)) if 0 <= i < 559 else None


def keys(va, n=200):
    """Disassemble, naming the key index after each sub/dec in a switch."""
    acc = None
    o = va - BASE
    for k, ins in enumerate(md.disasm(img[o:o + n * 15], va)):
        if k >= n:
            break
        note = ""
        if ins.mnemonic == "call" and ins.op_str == hex(LOOKUP):
            note = "   ; key lookup"
        if ins.mnemonic == "mov" and re.match(r"e[a-d]x, e[a-d]x$", ins.op_str):
            acc = 0
        if ins.mnemonic == "sub" and re.match(r"eax, (0x[0-9a-f]+|\d+)$", ins.op_str):
            acc = (acc or 0) + int(ins.op_str.split(",")[1], 0)
            note = f"   ; key {acc:#x} {keyname(acc)!r}"
        elif ins.mnemonic == "dec" and ins.op_str == "eax" and acc is not None:
            acc += 1
            note = f"   ; key {acc:#x} {keyname(acc)!r}"
        elif ins.mnemonic == "cmp" and re.match(r"e[a-d]x, (0x[0-9a-f]+|\d+)$", ins.op_str):
            v = int(ins.op_str.split(",")[1], 0)
            if keyname(v):
                note = f"   ; =key {keyname(v)!r}?"
        for v in re.findall(r"0x[0-9a-f]{6,8}", ins.op_str):
            sv = cstr(int(v, 16))
            if sv:
                note += f"   ; {sv!r}"
        print(f"{ins.address:08X}  {ins.mnemonic:7} {ins.op_str}{note}")
        if ins.mnemonic.startswith("ret") and k > 3:
            break


def resp(name):
    """Response class name -> factory -> vtable -> parser (slot 1)."""
    for va, at, f in refs(name):
        for ins in md.disasm(img[at - 1 - BASE:at - 1 - BASE + 0x60], at - 1):
            m = re.match(r"dword ptr \[esi\], (0x[0-9a-f]+)$", ins.op_str)
            if ins.mnemonic == "mov" and m:
                vt = int(m.group(1), 16)
                p = u32(vt + 4)
                print(f"; {name}: factory ref {at:08X}, vtable {vt:08X}, parser {p:08X}")
                keys(p, 400)
                return


def refs(text):
    out = []
    for m in re.finditer(re.escape(text.encode()) + b"\0", img):
        va = BASE + m.start()
        if img[m.start() - 1] not in (0, 0xCC) and not text.startswith("RS4:"):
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
    elif sys.argv[1] == "resp":
        resp(sys.argv[2])
    elif sys.argv[1] == "keys":
        keys(int(sys.argv[2], 16), int(sys.argv[3]) if len(sys.argv) > 3 else 200)
    else:
        dis(int(sys.argv[2], 16), int(sys.argv[3]) if len(sys.argv) > 3 else 60)
