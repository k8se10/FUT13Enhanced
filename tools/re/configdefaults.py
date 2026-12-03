"""Collect every config key the game reads with its built-in default.

Pattern (e.g. 0x00694B39): push <default>; push <"KEY">; mov ecx, reg;
call reg (cfg->vtbl[n](key, default)). Defaults are an imm32/imm8 int or a
string pointer. Output: KEY<TAB>kind<TAB>default, for server/blaze/src/config.rs.

Usage: python -I configdefaults.py
"""
import re
import struct

BASE = 0x400000
IMG = r"D:\FUT 13\dumps\fifa13_mem.bin"
TEXT = (0x401000, 0x401000 + 0x2B34800)
KEY = re.compile(r"[A-Z][A-Z0-9_]{3,63}")


def main():
    img = open(IMG, "rb").read()

    def cstr(va):
        o = va - BASE
        if not 0x2B00000 <= o < len(img):
            return None
        e = img.find(b"\0", o, o + 200)
        s = img[o:e]
        return s.decode() if e > o - 1 and all(32 <= c < 127 for c in s) else None

    t0 = TEXT[0] - BASE
    text = img[t0: TEXT[1] - BASE]
    out = {}
    # push key ; mov ecx, r32 (8B C8+r / 89 xx) ; call r32 (FF D0+r)
    for m in re.finditer(rb"\x68(....)(?:\x8b[\xc8-\xcf]|\x89[\xc1\xd1\xd9\xe9\xf1\xf9])\xff[\xd0-\xd7]", text, re.S):
        key = cstr(struct.unpack("<I", m.group(1))[0])
        if not key or not KEY.fullmatch(key):
            continue
        p = m.start()
        if text[p - 5] == 0x68:
            v = struct.unpack_from("<I", text, p - 4)[0]
            s = cstr(v)
            d = ("str", s) if s is not None else ("int", struct.unpack("<i", struct.pack("<I", v))[0])
        elif text[p - 2] == 0x6A:
            d = ("int", struct.unpack("<b", text[p - 1:p])[0])
        else:
            d = ("reg", "")
        out.setdefault(key, d)
    for k in sorted(out):
        print(f"{k}\t{out[k][0]}\t{out[k][1]}")


if __name__ == "__main__":
    main()
