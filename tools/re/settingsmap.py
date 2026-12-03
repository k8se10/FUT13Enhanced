"""Map which OSDKSettings groups / views / setting ids the game uses together.

The setting-id strings sit in pointer globals at 0x3C96048..0x3C960E0
(read from a memory dump). For every function in the decrypted image that
references one of those globals, list the ids it references, in order.
Functions that touch a group + view + data ids reveal the expected
group -> view -> data layout.

Usage: python -I settingsmap.py <stall-dump.dmp>
"""
import re
import struct
import sys

sys.path.insert(0, r"D:\FUT 13\tools\re")
from mdmp import Dump  # noqa: E402

BASE = 0x400000
IMG = r"D:\FUT 13\dumps\fifa13_mem.bin"
TEXT = (0x401000, 0x401000 + 0x2B34800)
GLOBALS = (0x3C96048, 0x3C960E4)


def main():
    d = Dump(sys.argv[1])
    img = open(IMG, "rb").read()
    names = {}
    for g in range(GLOBALS[0], GLOBALS[1], 4):
        v = struct.unpack("<I", d.read(g, 4))[0]
        b = (d.read(v, 48) or b"").split(b"\0")[0]
        if b and all(32 <= c < 127 for c in b):
            names[g] = b.decode()

    text = img[TEXT[0] - BASE: TEXT[1] - BASE]
    pat = re.compile(b"|".join(re.escape(struct.pack("<I", g)) for g in names))
    refs = [(TEXT[0] + m.start(), struct.unpack("<I", m.group())[0]) for m in pat.finditer(text)]

    def func_start(va):
        o = va - BASE
        s = img.rfind(b"\xcc\x55\x8b\xec", o - 0x4000, o)
        return BASE + s + 1 if s >= 0 else None

    funcs = {}
    for va, g in refs:
        f = func_start(va)
        funcs.setdefault(f, []).append((va, names[g]))

    groups = {"O_SG_USER", "O_SG_TCKR", "O_SG_QMSG"}
    views = {"MUPSET", "INV", "UGEN", "UACCT", "ULCKR"}
    for f in sorted(funcs, key=lambda x: x or 0):
        seq = [n for _, n in sorted(funcs[f])]
        if not (set(seq) & (groups | views)):
            continue
        print(f"{f:08X}: " + " ".join(seq))


if __name__ == "__main__":
    main()
