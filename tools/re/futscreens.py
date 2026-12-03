"""Which CardsDLL script functions each FUT screen refers to.

Reads the screen packages from the player's own install (cards0.big, read
only) and prints names only; nothing of EA's is written out. The function
names come from CardsDLL's registration code.

Usage: python futscreens.py [screen-name ...]   (all screens by default)
"""
import io
import os
import re
import struct
import sys

from bigfile import entries, read
from cards import BASE, cstr, img

GAME = os.environ.get("FIFA13_GAME_DIR", r"D:\FIFA 13\Game")
ARCHIVE = os.path.join(GAME, "dlc", "dlc_CardsDLL", "dlc", "cards0.big")


def script_functions():
    """name -> handler: `mov [slot], handler` then `mov [slot+4], name`."""
    stores, at = {}, img.find(b"\xc7\x05")
    while 0 <= at < 0x15C000:
        slot, value = struct.unpack_from("<II", img, at + 2)
        stores[slot] = value
        at = img.find(b"\xc7\x05", at + 1)
    out = {}
    for slot, value in stores.items():
        handler = stores.get(slot - 4, 0)
        if 0x1015C000 <= value < 0x10182000 and BASE < handler < 0x1015C000:
            name = cstr(value)
            if name and re.fullmatch(r"[A-Za-z_]\w+", name):
                out[name] = handler
    return out


def screens():
    with open(ARCHIVE, "rb") as f:
        for path, off, size in list(entries(f)):
            if path.endswith(".big") and "/ion_fut/" in path and "/artassets/" not in path:
                inner = io.BytesIO(read(f, off, size))
                data = b"".join(read(inner, o, s) for _, o, s in list(entries(inner)))
                yield path.rsplit("/", 1)[1][:-4], data


def main():
    names = script_functions()
    wanted = sys.argv[1:]
    for screen, data in screens():
        if wanted and screen not in wanted:
            continue
        words = {w.decode() for w in re.findall(rb"[A-Za-z_]\w{3,}", data)}
        used = sorted(words & names.keys())
        if used:
            print(f"{screen} ({len(used)}): {' '.join(used)}")


if __name__ == "__main__":
    main()
