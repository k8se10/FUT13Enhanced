"""Disassemble fifa13.exe functions from the decrypted memory image, with
string annotations.  Usage: python exedis.py <addr> [bytes]  |  --callers <addr>
"""
import re
import struct
import sys

import capstone

BASE = 0x400000
img = open(r"D:\FUT 13\dumps\fifa13_mem.bin", "rb").read()
md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)


def cstr(va):
    o = va - BASE
    if not 0 <= o < len(img):
        return None
    e = img.find(b"\0", o, o + 120)
    s = img[o:e]
    return s.decode() if len(s) >= 2 and all(32 <= c < 127 for c in s) else None


def func_start(va):
    s = img.rfind(b"\xcc\x55\x8b\xec", va - BASE - 0x2000, va - BASE)
    return BASE + s + 1 if s >= 0 else None


def dis(a, n=0x200):
    for i in md.disasm(img[a - BASE:a - BASE + n], a):
        notes = [repr(cstr(int(v, 16))) for v in re.findall(r"0x[0-9a-f]{6,8}", i.op_str) if cstr(int(v, 16))]
        yield i, f"{i.address:08X} {i.mnemonic} {i.op_str}" + (f"   ; {notes[0]}" if notes else "")
        if i.mnemonic == "int3":
            break


def callers(t):
    text = img[0x1000:0x1000 + 0x2B34800]
    pos = 0
    while True:
        pos = text.find(b"\xe8", pos)
        if pos < 0:
            return
        at = BASE + 0x1000 + pos
        if len(text) - pos >= 5 and (at + 5 + struct.unpack_from("<i", text, pos + 1)[0]) & 0xFFFFFFFF == t:
            yield at
        pos += 1


if __name__ == "__main__":
    if sys.argv[1] == "--callers":
        for c in callers(int(sys.argv[2], 16)):
            print(f"{c:08X} in {func_start(c):08X}")
    else:
        for _, line in dis(int(sys.argv[1], 16), int(sys.argv[2], 0) if len(sys.argv) > 2 else 0x200):
            print(line)
