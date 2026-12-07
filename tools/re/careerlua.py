"""List the native functions FIFA 13's career Lua scripts can call.

The career ScriptService registers every entry of one table with
lua_pushcclosure + lua_setfield(L, LUA_GLOBALSINDEX, name) (0xC99770). Each
entry is 12 bytes: name pointer, argument count, native function. Static
initialisers fill it before main, so the memory image holds the whole table.

Script use is counted from the scripts extracted to dumps/career/files, if
they are there.

Usage: python careerlua.py [--md]     (--md: the Markdown for re_notes)
"""
import os
import re
import struct
import sys

from exedis import BASE, cstr, img

TABLE, COUNT = 0x3D756F0, 0x3D769B0   # career natives (registered by 0xC99770)
SCRIPTS = r"D:\FUT 13\dumps\career\files"


def u32(va):
    return struct.unpack_from("<I", img, va - BASE)[0]


def natives():
    for k in range(u32(COUNT)):
        a = TABLE + 12 * k
        yield cstr(u32(a)), u32(a + 4), u32(a + 8)


def script_calls():
    """name -> number of scripts that call it."""
    used = {}
    for root, _, files in os.walk(SCRIPTS):
        for f in files:
            if f.endswith(".lua"):
                text = open(os.path.join(root, f), encoding="latin-1").read()
                for name in set(re.findall(r"\b([A-Za-z_]\w*)\s*\(", text)):
                    used[name] = used.get(name, 0) + 1
    return used


def main():
    rows = list(natives())
    used = script_calls()
    if "--md" not in sys.argv:
        for name, argc, fn in rows:
            print(f"{fn:08X} {argc} {name} {used.get(name, 0)}")
        print(f"{len(rows)} natives, capacity {(COUNT - TABLE) // 12}")
        return
    print("| Native | Args | Address | Scripts using it |")
    print("|---|---|---|---|")
    for name, argc, fn in sorted(rows, key=lambda r: r[0].lower()):
        print(f"| `{name}` | {argc} | `0x{fn:X}` | {used.get(name, 0)} |")


if __name__ == "__main__":
    main()
