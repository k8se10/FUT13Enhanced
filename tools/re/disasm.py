"""Disassemble the in-memory fifa13 image (dumps/fifa13_mem.bin, base 0x400000).

Usage: python disasm.py <va_hex> <count> [image]
Annotates immediates that point at ASCII strings in the image.
"""
import sys
import capstone

BASE = 0x400000
img_path = sys.argv[3] if len(sys.argv) > 3 else r"D:\FUT 13\dumps\fifa13_mem.bin"
img = open(img_path, "rb").read()


def cstr(va):
    o = va - BASE
    if not (0 <= o < len(img)):
        return None
    e = img.find(b"\0", o, o + 100)
    s = img[o:e]
    if len(s) >= 3 and all(32 <= c < 127 for c in s):
        return s.decode()
    return None


def main():
    va, count = int(sys.argv[1], 16), int(sys.argv[2])
    md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
    md.skipdata = True
    code = img[va - BASE: va - BASE + count * 16]
    n = 0
    for ins in md.disasm(code, va):
        note = ""
        for tok in ins.op_str.replace(",", " ").replace("[", " ").replace("]", " ").split():
            if tok.startswith("0x"):
                try:
                    s = cstr(int(tok, 16))
                except ValueError:
                    s = None
                if s:
                    note = f'   ; "{s}"'
        print(f"{ins.address:08X}  {ins.mnemonic:7} {ins.op_str}{note}")
        n += 1
        if n >= count:
            break


if __name__ == "__main__":
    main()
