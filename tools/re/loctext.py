"""Dump FIFA 13's language table (data/loc/<lang>.db from locale.big) as
key<TAB>text, decoded the way loader/text.c does.

Usage: python loctext.py <lang.db> [regex]     (regex matched on key or text)
Extract the .db first with bigfile.py into dumps/ (EA text: never commit).
"""
import re
import struct
import sys

RECORD = 16


def rows(path):
    d = open(path, "rb").read()
    assert d[:4] == b"DB\0\x08"
    tables = struct.unpack_from("<I", d, 16)[0]
    at = 24 + tables * 8 + 4 + struct.unpack_from("<I", d, 28)[0]
    n = d[at + 18] | d[at + 19] << 8
    pos = at + 36 + d[at + 24] * 16
    block = d[pos + n * RECORD:]

    def decode(off, long_form):
        if long_form:
            length, at2 = block[off] << 8 | block[off + 1], off + 2
        else:
            length, at2 = block[off], off + 1
        out, node = bytearray(), 0
        while len(out) < length:
            byte = block[at2]
            at2 += 1
            for b in range(7, -1, -1):
                if len(out) >= length:
                    break
                bit = byte >> b & 1
                child, leaf = block[node * 4 + 2 * bit], block[node * 4 + 2 * bit + 1]
                if child:
                    node = child
                else:
                    out.append(leaf)
                    node = 0
        return out.decode("latin-1")

    for r in range(n):
        text, _, key, _ = struct.unpack_from("<IIII", d, pos + r * RECORD)
        try:
            yield decode(key, False), decode(text, True)
        except IndexError:  # a record past the block, as text.c skips
            continue


if __name__ == "__main__":
    want = re.compile(sys.argv[2], re.I) if len(sys.argv) > 2 else None
    for k, v in rows(sys.argv[1]):
        if not want or want.search(k) or want.search(v):
            print(f"{k}\t{v}")
