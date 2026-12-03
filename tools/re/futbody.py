"""Every JSON request body CardsDLL can send: the keys each builder writes.

Builders name keys through 0x1005BA10(index into the key table), then call a
writer; this walks each function that does so, in code order, so repeated or
conditional keys show as written in the code.

Usage: python futbody.py
"""
import collections
import re
import struct

from cards import BASE, KEYS, cstr, img, md, u32

KEY_NAME_FN = 0x1005BA10
WRITE_KEY = 0x1014B540
WRITERS = {0x1014B6C0: "int", 0x1014B820: "string", 0x1014B7B0: "bool",
           0x1014B620: "array", 0x1014B4E0: "object"}


def body(start, limit=0x1800):
    pos = start
    while pos < start + limit:
        for i in md.disasm(img[pos - BASE:start + limit - BASE], pos):
            if i.mnemonic == "int3":
                return
            yield i
            pos = i.address + i.size
        pos += 1


def builders():
    out = collections.defaultdict(list)
    at = img.find(b"\xe8")
    while 0 <= at < 0x15C000:
        a = BASE + at
        if a + 5 + struct.unpack_from("<i", img, at + 1)[0] == KEY_NAME_FN:
            start = BASE + img.rfind(b"\xcc\x55\x8b\xec", 0, at) + 1
            out[start].append(a)
        at = img.find(b"\xe8", at + 1)
    return sorted(out)


def keys(start):
    rows, pushed = [], None
    for i in body(start):
        if i.mnemonic == "push" and re.fullmatch(r"0x[0-9a-f]+|\d+", i.op_str):
            pushed = int(i.op_str, 0)
        elif i.mnemonic == "push" and i.op_str.startswith("0x10"):
            text = cstr(int(i.op_str, 16))
            if text and not text.startswith("FUT "):
                rows.append([repr(text), "literal"])
        elif i.mnemonic == "call" and i.op_str.startswith("0x"):
            target = int(i.op_str, 16)
            if target == KEY_NAME_FN and pushed is not None and pushed < 559:
                rows.append([cstr(u32(KEYS + 4 * pushed)), ""])
            elif target in WRITERS and rows and not rows[-1][1]:
                rows[-1][1] = WRITERS[target]
    return rows


if __name__ == "__main__":
    for start in builders():
        print(f"0x{start:08X}: " + ", ".join(f"{k}({t})" if t else k for k, t in keys(start)))
