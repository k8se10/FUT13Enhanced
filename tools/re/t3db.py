"""Read an EA t3db database (e.g. FUT's cards_ng_db.db) with its meta XML.

Usage:
    python t3db.py tables <db> <meta.xml>
    python t3db.py fields <db> <meta.xml> <table>
    python t3db.py rows   <db> <meta.xml> <table> [limit]
The database is EA's: keep extracted copies under dumps/ (gitignored).
"""
import struct
import sys
import xml.etree.ElementTree as ET


class Meta:
    def __init__(self, path):
        root = ET.parse(path).getroot()
        self.tables, self.fields = {}, {}
        for t in root.iter("table"):
            self.tables[t.get("shortname")] = t.get("name")
            self.fields[t.get("shortname")] = {
                f.get("shortname"): (f.get("name"), int(f.get("rangelow") or 0))
                for f in t.iter("field")
            }


class Db:
    def __init__(self, path, meta_path):
        self.d = open(path, "rb").read()
        assert self.d[:4] == b"DB\x00\x08", "not a t3db file"
        self.meta = Meta(meta_path)
        count = struct.unpack_from("<I", self.d, 16)[0]
        base = 24 + count * 8 + 4
        self.offsets = {}
        for i in range(count):
            short, off = struct.unpack_from("<4sI", self.d, 24 + i * 8)
            short = short.decode("latin1")
            self.offsets[self.meta.tables.get(short, short)] = (short, base + off)

    def header(self, name):
        short, at = self.offsets[name]
        _, rec_size, _, strlen, n_alloc, n_valid = struct.unpack_from("<4I2H", self.d, at)
        n_fields = self.d[at + 24]
        pos = at + 36
        fields = []
        for _ in range(n_fields):
            ftype, bit, fshort, depth = struct.unpack_from("<2I4sI", self.d, pos)
            fshort = fshort.decode("latin1")
            fname, low = self.meta.fields[short].get(fshort, (fshort, 0))
            fields.append((fname, ftype, bit, depth, low))
            pos += 16
        fields.sort(key=lambda f: f[2])
        return fields, rec_size, n_valid, pos, strlen

    def huffman(self, tree, at):
        """One compressed string: a length byte, then bits (MSB first) walked
        through a tree of 4-byte nodes (child, leaf) x 2. UTF-8."""
        length, out, node = self.d[at], bytearray(), 0
        while len(out) < length:
            at += 1
            for b in range(7, -1, -1):
                bit = self.d[at] >> b & 1
                child, leaf = tree[node * 4 + 2 * bit], tree[node * 4 + 2 * bit + 1]
                if child:
                    node = child
                else:
                    out.append(leaf)
                    node = 0
                    if len(out) == length:
                        break
        return out.decode("utf-8", "replace")

    def rows(self, name):
        fields, rec_size, n_valid, pos, _ = self.header(name)
        block = pos + n_valid * rec_size
        compressed = [bit for _, ftype, bit, _, _ in fields if ftype in (13, 14)]
        offsets = [
            struct.unpack_from("<i", self.d, pos + r * rec_size + bit // 8)[0]
            for r in range(n_valid) for bit in compressed
        ]
        tree = self.d[block: block + min((o for o in offsets if o >= 0), default=0)]
        for r in range(n_valid):
            rec = self.d[pos + r * rec_size: pos + (r + 1) * rec_size]
            bits = int.from_bytes(rec, "little")
            row = {}
            for fname, ftype, bit, depth, low in fields:
                if ftype == 0:
                    raw = rec[bit // 8: bit // 8 + depth // 8]
                    row[fname] = raw.split(b"\0")[0].decode("utf-8", "replace")
                elif ftype == 3:
                    row[fname] = ((bits >> bit) & ((1 << depth) - 1)) + low
                elif ftype == 4:
                    row[fname] = struct.unpack_from("<f", rec, bit // 8)[0]
                elif ftype == 13:
                    off = struct.unpack_from("<i", rec, bit // 8)[0]
                    row[fname] = self.huffman(tree, block + off) if off >= 0 else ""
                else:  # other types: not decoded
                    row[fname] = None
            yield row


def main():
    cmd, db = sys.argv[1], Db(sys.argv[2], sys.argv[3])
    if cmd == "tables":
        for name in sorted(db.offsets):
            _, _, n, _, _ = db.header(name)
            print(f"{n:6} {name}")
    elif cmd == "fields":
        fields, size, n, _, _ = db.header(sys.argv[4])
        print(f"{n} records of {size} bytes")
        for fname, ftype, bit, depth, low in fields:
            print(f"  {fname:28} type {ftype:2} bit {bit:4} depth {depth:4} low {low}")
    elif cmd == "rows":
        limit = int(sys.argv[5]) if len(sys.argv) > 5 else 10
        for i, row in enumerate(db.rows(sys.argv[4])):
            if i >= limit:
                break
            print(row)


if __name__ == "__main__":
    main()
