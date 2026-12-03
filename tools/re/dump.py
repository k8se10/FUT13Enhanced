"""Hex dump of a region of a PE file, decoding u32s that look like TDF tags,
with section/VA info.

Usage: python -I dump.py <exe> <file_offset_hex> <length>
"""
import struct, sys

def sections(data):
    pe = struct.unpack_from("<I", data, 0x3C)[0]
    nsec = struct.unpack_from("<H", data, pe + 6)[0]
    optsz = struct.unpack_from("<H", data, pe + 20)[0]
    base = struct.unpack_from("<I", data, pe + 24 + 28)[0]
    out = []
    for i in range(nsec):
        o = pe + 24 + optsz + 40 * i
        name = data[o:o+8].rstrip(b"\0").decode()
        vsz, va, rsz, raw = struct.unpack_from("<IIII", data, o + 8)
        out.append((name, va, vsz, raw, rsz))
    return base, out

def off_to_va(base, secs, off):
    for n, va, vsz, raw, rsz in secs:
        if raw <= off < raw + rsz:
            return base + va + (off - raw), n
    return None, None

def tagname(v):
    if v & 0xFF:
        return None
    t = v >> 8
    s = ""
    for i in range(4):
        c = (t >> (18 - 6 * i)) & 0x3F
        if c:
            ch = chr(c + 0x20)
            if not (ch.isupper() or ch.isdigit()):
                return None
            s += ch
    return s if len(s) >= 2 and (t >> 18) else None

def main():
    data = open(sys.argv[1], "rb").read()
    base, secs = sections(data)
    start, length = int(sys.argv[2], 16), int(sys.argv[3])
    for off in range(start, start + length, 4):
        v = struct.unpack_from("<I", data, off)[0]
        va, sec = off_to_va(base, secs, off)
        t = tagname(v)
        note = f"TAG {t}" if t else ""
        if not t:
            for n, sva, vsz, raw, rsz in secs:
                if base + sva <= v < base + sva + vsz:
                    note = f"-> VA in {n}"
        print(f"{off:08X} {va:08X} {sec:6} {v:08X} {note}")


if __name__ == "__main__":
    main()
