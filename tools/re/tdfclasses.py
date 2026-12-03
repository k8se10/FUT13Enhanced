"""Extract BlazeSDK TDF member tables from fifa13.exe.

Each member entry in .rdata starts with:
    u32 tag (3-byte tag << 8), u32 info (offset<<16 | category<<8 | type)
followed by type-dependent default data. Entry size is found adaptively
(the next entry starts where the next tag-looking word is). Members within
one class are sorted by tag. The first member's tag word has low byte 0x01,
which marks a class start; order resets and non-entry data also end a class.

Usage:
    python -I tdfclasses.py <exe> dump  > classes.txt
    python -I tdfclasses.py <exe> find TAG [TAG ...]   (classes containing all tags)
"""
import struct
import sys

TYPE_NAMES = {
    0x00: "map", 0x01: "list", 0x04: "string", 0x0A: "struct", 0x0E: "u8/bool",
    0x0F: "?0F", 0x15: "int?15", 0x18: "u64", 0x06: "?06", 0x02: "?02",
}


def tagname(v):
    # low byte 0x01 marks the first member of a class
    if v & 0xFF not in (0, 1):
        return None
    t = v >> 8
    if not (t >> 18):
        return None
    s = ""
    for i in range(4):
        c = (t >> (18 - 6 * i)) & 0x3F
        if c:
            ch = chr(c + 0x20)
            if not (ch.isupper() or ch.isdigit()):
                return None
            s += ch
        elif i < 2:
            return None
    return s


def plausible_info(info):
    typ = info & 0xFF
    return typ < 0x40 and (info >> 16) < 0x4000


def parse(data, start, end):
    classes, cur, prev_tag = [], [], -1
    off = start
    while off < end - 8:
        v, info = struct.unpack_from("<II", data, off)
        name = tagname(v)
        if name and plausible_info(info):
            # entry size: distance to next tag-looking word with plausible info
            size = None
            for s in (8, 12, 16, 20, 24):
                if off + s + 8 > end:
                    continue
                nv, ninfo = struct.unpack_from("<II", data, off + s)
                if tagname(nv) and plausible_info(ninfo):
                    size = s
                    break
            if ((v & 0xFF) == 1 or (v & ~0xFF) <= prev_tag) and cur:
                classes.append(cur)
                cur = []
            extra = data[off + 8: off + (size or 12)]
            cur.append((off, name, info, extra))
            prev_tag = v & ~0xFF
            off += size or 12
            if size is None and cur:
                classes.append(cur)
                cur, prev_tag = [], -1
        else:
            if cur:
                classes.append(cur)
                cur, prev_tag = [], -1
            off += 4
    if cur:
        classes.append(cur)
    return classes


def fmt_member(m):
    off, name, info, extra = m
    typ = info & 0xFF
    tn = TYPE_NAMES.get(typ, f"t{typ:02X}")
    return f"{name}:{tn}"


def main():
    exe, mode = sys.argv[1], sys.argv[2]
    data = open(exe, "rb").read()
    # Region where the tag tables live (found by tag scan): widen generously.
    classes = parse(data, 0x02A00000, 0x02D00000)
    classes = [c for c in classes if len(c) >= 1]
    if mode == "dump":
        for c in classes:
            print(f"{c[0][0]:08X} [{len(c)}] " + " ".join(fmt_member(m) for m in c))
    elif mode == "find":
        want = set(t.upper() for t in sys.argv[3:])
        for c in classes:
            names = {m[1] for m in c}
            if want <= names:
                print(f"{c[0][0]:08X} [{len(c)}] " + " ".join(fmt_member(m) for m in c))


if __name__ == "__main__":
    main()
