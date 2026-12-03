"""Find where Blaze TDF tags appear in fifa13.exe, in a few candidate encodings.

Usage: python -I tagscan.py <exe> TAG [TAG ...]
"""
import sys

def tag_u24(tag):
    v = 0
    t = tag.upper().ljust(4, "\0")
    for i, ch in enumerate(t[:4]):
        c = (ord(ch) - 0x20) & 0x3F if ch != "\0" else 0
        v |= c << (18 - 6 * i)
    return v

def main():
    data = open(sys.argv[1], "rb").read()
    for tag in sys.argv[2:]:
        v = tag_u24(tag)
        forms = {
            "u32 tag<<8 LE": (v << 8).to_bytes(4, "little"),
            "u32 tag<<8 BE": (v << 8).to_bytes(4, "big"),
            "u32 tag LE": v.to_bytes(4, "little"),
            "3 bytes BE": v.to_bytes(3, "big"),
        }
        for name, pat in forms.items():
            hits, start = [], 0
            while len(hits) < 8:
                i = data.find(pat, start)
                if i < 0:
                    break
                hits.append(i)
                start = i + 1
            if hits:
                print(f"{tag:5} {name:15} {pat.hex()}  {len(hits)}{'+' if len(hits)==8 else ''} hits: " + " ".join(f"{h:08X}" for h in hits))

main()
