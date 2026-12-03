"""Read EA BIG4/BIGF archives (and their chunkzip entries), for analysis.

Usage:
    python bigfile.py list <archive> [name-substring]
    python bigfile.py grep <archive> <text>...     names of entries containing text
    python bigfile.py get  <archive> <entry> <out>
Extracted files are EA's: keep them under dumps/ (gitignored), never commit.
"""
import struct
import sys
import zlib


def entries(f):
    head = f.read(16)
    assert head[:4] in (b"BIG4", b"BIGF"), "not a BIG archive"
    count = struct.unpack(">I", head[8:12])[0]
    first = struct.unpack(">I", head[12:16])[0]
    f.seek(16)
    table = f.read(max(first - 16, count * 80))
    pos = 0
    for _ in range(count):
        off, size = struct.unpack_from(">II", table, pos)
        end = table.index(b"\0", pos + 8)
        yield table[pos + 8:end].decode("latin1"), off, size
        pos = end + 1


def unchunk(data):
    """chunkzip: 'chunkzip' header, then raw-deflate chunks."""
    if data[:8] != b"chunkzip":
        return data
    _ver, total, _chunk, nchunks, _align = struct.unpack_from(">5I", data, 8)
    out = bytearray()
    pos = 40
    for _ in range(nchunks):
        for skip in range(0, 33):
            at = pos + skip
            if at + 8 > len(data):
                break
            csize, ctype = struct.unpack_from(">II", data, at)
            if ctype == 1 and 0 < csize <= len(data) - at - 8:
                out += zlib.decompress(data[at + 8: at + 8 + csize], -15)
                pos = at + 8 + csize
                break
        else:
            break
    return bytes(out) if out else data


def read(f, off, size):
    f.seek(off)
    return unchunk(f.read(size))


def main():
    cmd, path = sys.argv[1], sys.argv[2]
    with open(path, "rb") as f:
        items = list(entries(f))
        if cmd == "list":
            sub = sys.argv[3].lower() if len(sys.argv) > 3 else ""
            for n, off, size in items:
                if sub in n.lower():
                    print(f"{off:#010x} {size:8} {n}")
            print(f"({len(items)} entries)")
        elif cmd == "grep":
            pats = [p.encode() for p in sys.argv[3:]]
            for n, off, size in items:
                try:
                    data = read(f, off, size)
                except zlib.error as e:
                    print(f"!! {n}: {e}")
                    continue
                hit = [p.decode() for p in pats if p in data]
                if hit:
                    print(f"{n} ({len(data)}): {hit}")
        elif cmd == "get":
            for n, off, size in items:
                if n == sys.argv[3]:
                    open(sys.argv[4], "wb").write(read(f, off, size))
                    return
            sys.exit("entry not found")


if __name__ == "__main__":
    main()
