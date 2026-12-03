"""Find 4-byte little-endian references to given VAs in a PE file, then dump
the 32 bytes around each hit (to read class descriptors that point at member
tables).

Usage: python -I xref.py <exe> <va_hex> [...]
"""
import struct, sys
sys.path.insert(0, __import__("os").path.dirname(__file__))
from dump import sections, off_to_va  # noqa: E402

data = open(sys.argv[1], "rb").read()
base, secs = sections(data)

def va_to_off(va):
    for n, sva, vsz, raw, rsz in secs:
        if base + sva <= va < base + sva + rsz:
            return raw + va - base - sva
    return None

def cstr(va):
    o = va_to_off(va)
    if o is None:
        return None
    e = data.find(b"\0", o, o + 200)
    s = data[o:e]
    return s.decode("latin1") if s and all(32 <= b < 127 for b in s) else None

for a in sys.argv[2:]:
    va = int(a, 16)
    pat = struct.pack("<I", va)
    i = 0
    print(f"== refs to {va:08X}")
    while True:
        i = data.find(pat, i)
        if i < 0:
            break
        hva, sec = off_to_va(base, secs, i)
        words = struct.unpack_from("<12I", data, i - 16)
        desc = []
        for w in words:
            s = cstr(w)
            desc.append(f"{w:08X}" + (f'("{s}")' if s else ""))
        print(f"  at off {i:08X} va {hva:08X} {sec}: " + " ".join(desc))
        i += 1
