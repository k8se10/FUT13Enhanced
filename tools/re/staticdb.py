"""Build a static index of fifa13.exe from the decrypted memory image, to read
and grep instead of tracing one call at a time.

Writes to dumps/static/ (gitignored: it is derived from EA's code):
  asm.txt        every instruction, string immediates annotated, functions
                 headed "== FUNC <addr> <class::slot or ''>"
  funcs.tsv      func  size  ninstr  ncallers  ncallees  strings(;-joined)
  calls.tsv      caller_func  site  target      (direct calls and jumps)
  strrefs.tsv    func  site  string
  consts.tsv     func  site  imm               (immediates >= 0x10000 that
                                                aren't code or string addresses)
  vtables.tsv    vtable  class  slot  func      (from RTTI)
  globals.tsv    func  site  address            (memory operands in .data/.bss)

Usage: python staticdb.py   (several minutes; run in the background)
"""
import bisect
import collections
import os
import re
import struct
import sys

import capstone

BASE = 0x400000
IMG = r"D:\FUT 13\dumps\fifa13_mem.bin"
OUT = r"D:\FUT 13\dumps\static"
TEXT0, TEXT1 = 0x401000, 0x401000 + 0x2B34800
DATA0 = 0x2F36000

img = open(IMG, "rb").read()
END = BASE + len(img)


def u32(va):
    return struct.unpack_from("<I", img, va - BASE)[0]


def cstr(va):
    o = va - BASE
    if not 0 <= o < len(img) or TEXT0 <= va < TEXT1:
        return None
    e = img.find(b"\0", o, o + 200)
    if e < 0:
        return None
    s = img[o:e]
    if len(s) >= 3 and all(32 <= c < 127 for c in s):
        return s.decode()
    return None


def rtti():
    """vtable -> class name, from complete object locators."""
    names = {}
    # Type descriptors: vftable ptr, spare, ".?AV...@@"
    for m in re.finditer(rb"\.\?A[VU][A-Za-z0-9_@?$<>,]+@@\x00", img):
        td = BASE + m.start() - 8
        names[td] = m.group()[4:-3].decode("latin-1")
    cols = {}
    p = struct.pack
    for td, name in names.items():
        needle = p("<I", td)
        i = img.find(needle)
        while i >= 0:
            col = BASE + i - 12
            if u32(col) == 0 and DATA0 <= col < END:
                cols[col] = name
            i = img.find(needle, i + 1)
    vts = {}
    for col, name in cols.items():
        needle = p("<I", col)
        i = img.find(needle)
        while i >= 0:
            vt = BASE + i + 4
            if TEXT0 <= u32(vt) < TEXT1:
                vts[vt] = name.split("@")[::-1]
                vts[vt] = "::".join(x for x in vts[vt] if x)
            i = img.find(needle, i + 1)
    return vts


def main():
    os.makedirs(OUT, exist_ok=True)
    text = img[TEXT0 - BASE:TEXT1 - BASE]
    print("rtti...", flush=True)
    vts = rtti()
    slot_name = {}
    with open(os.path.join(OUT, "vtables.tsv"), "w") as f:
        for vt in sorted(vts):
            k = 0
            while True:
                fn = u32(vt + 4 * k)
                if not TEXT0 <= fn < TEXT1 or (k and vt + 4 * k in vts):
                    break
                f.write(f"{vt:08X}\t{vts[vt]}\t{k}\t{fn:08X}\n")
                slot_name.setdefault(fn, f"{vts[vt]}#{k}")
                k += 1
    print(len(vts), "vtables", flush=True)

    print("function starts...", flush=True)
    starts = set(slot_name)
    for m in re.finditer(rb"\xcc\x55\x8b\xec", text):
        starts.add(TEXT0 + m.start() + 1)
    pos = 0
    while True:
        pos = text.find(b"\xe8", pos)
        if pos < 0 or pos + 5 > len(text):
            break
        t = (TEXT0 + pos + 5 + struct.unpack_from("<i", text, pos + 1)[0]) & 0xFFFFFFFF
        if TEXT0 <= t < TEXT1 and text[t - TEXT0 - 1] in (0xCC, 0xC3, 0x90):
            starts.add(t)
        pos += 1
    starts = sorted(starts)
    print(len(starts), "starts", flush=True)

    md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
    info = collections.defaultdict(lambda: [0, 0, set(), []])  # size, n, callees, strings
    callers = collections.defaultdict(set)
    hexnum = re.compile(r"0x[0-9a-f]+")
    fa = open(os.path.join(OUT, "asm.txt"), "w", encoding="utf-8")
    fc = open(os.path.join(OUT, "calls.tsv"), "w")
    fs = open(os.path.join(OUT, "strrefs.tsv"), "w", encoding="utf-8")
    fk = open(os.path.join(OUT, "consts.tsv"), "w")
    fg = open(os.path.join(OUT, "globals.tsv"), "w")
    cur = None
    addr = TEXT0
    done = 0
    while addr < TEXT1:
        progressed = False
        for (a, size, mn, ops) in md.disasm_lite(text[addr - TEXT0:min(addr - TEXT0 + 0x10000, len(text))], addr):
            progressed = True
            i = bisect.bisect_right(starts, a) - 1
            f = starts[i] if i >= 0 else 0
            if a == f:
                cur = f
                fa.write(f"\n== FUNC {f:08X} {slot_name.get(f, '')}\n")
            note = ""
            for v in hexnum.findall(ops):
                n = int(v, 16)
                if n < 0x10000:
                    continue
                s = cstr(n)
                if s:
                    note = f"   ; {s!r}"
                    fs.write(f"{f:08X}\t{a:08X}\t{s}\n")
                    info[f][3].append(s)
                elif TEXT0 <= n < TEXT1:
                    if mn in ("call", "jmp") or mn.startswith("j"):
                        fc.write(f"{f:08X}\t{a:08X}\t{n:08X}\n")
                        if mn == "call" or not (f <= n < (starts[i + 1] if i + 1 < len(starts) else TEXT1)):
                            info[f][2].add(n)
                            callers[n].add(f)
                    if n in slot_name:
                        note = f"   ; {slot_name[n]}"
                elif DATA0 <= n < END:
                    if "[" in ops:
                        fg.write(f"{f:08X}\t{a:08X}\t{n:08X}\n")
                else:
                    fk.write(f"{f:08X}\t{a:08X}\t{n:08X}\n")
            fa.write(f"{a:08X} {mn} {ops}{note}\n")
            info[f][0] += size
            info[f][1] += 1
            addr = a + size
        if not progressed:
            addr += 1
        if addr - TEXT0 > done + 0x200000:
            done = addr - TEXT0
            print(f"{done * 100 // (TEXT1 - TEXT0)}%", flush=True)
    for h in (fa, fc, fs, fk, fg):
        h.close()
    with open(os.path.join(OUT, "funcs.tsv"), "w", encoding="utf-8") as f:
        for fn in starts:
            if fn not in info:
                continue
            size, n, callees, strs = info[fn]
            f.write(f"{fn:08X}\t{size}\t{n}\t{len(callers[fn])}\t{len(callees)}\t{slot_name.get(fn, '')}\t{';'.join(dict.fromkeys(strs))[:2000]}\n")
    print("done", flush=True)


if __name__ == "__main__":
    sys.exit(main())
