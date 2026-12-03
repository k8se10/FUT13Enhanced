"""Find id->name switch functions in the decrypted fifa13 image and print
their tables. BlazeSDK generates one per component for command names,
notification names and error names, shaped like (found at 0x011EA920):

    push ebp; mov ebp, esp
    movzx eax, word ptr [ebp+8]      ; or mov eax, [ebp+8]
    (dec eax | sub eax, imm8/imm32)
    cmp eax, imm ; ja default
    jmp dword ptr [eax*4 + table]    ; FF 24 85 <table>
    ... case: mov eax, <string>; pop ebp; ret 4

Some switches add a byte table first (movzx eax, byte [eax + bytetable];
jmp [eax*4 + table]); both forms are handled.

Usage: python switchnames.py [substring-filter] > switches.txt
"""
import re
import struct
import sys

BASE = 0x400000
IMG = r"D:\FUT 13\dumps\fifa13_mem.bin"
TEXT = (0x401000, 0x401000 + 0x2B34800)


def main():
    img = open(IMG, "rb").read()
    filt = sys.argv[1] if len(sys.argv) > 1 else None

    def u32(va):
        return struct.unpack_from("<I", img, va - BASE)[0]

    def cstr(va):
        o = va - BASE
        if not 0 <= o < len(img):
            return None
        e = img.find(b"\0", o, o + 100)
        s = img[o:e]
        return s.decode() if len(s) >= 2 and all(32 <= c < 127 for c in s) else None

    def case_name(target):
        o = target - BASE
        if 0 <= o < len(img) - 5 and img[o] == 0xB8:
            return cstr(struct.unpack_from("<I", img, o + 1)[0])
        return None

    text = img[TEXT[0] - BASE: TEXT[1] - BASE]
    # find "jmp dword ptr [eax*4 + table]" = FF 24 85 imm32
    for m in re.finditer(rb"\xff\x24\x85", text):
        jva = TEXT[0] + m.start()
        table = struct.unpack_from("<I", text, m.start() + 3)[0]
        # look back up to 40 bytes for the bias (dec eax / sub eax, imm) and cmp bound
        back = img[jva - BASE - 40: jva - BASE]
        bias = 0
        bound = None
        # cmp eax, imm8 (83 F8 xx) or imm32 (3D xxxxxxxx), followed by ja
        mb = list(re.finditer(rb"\x83\xf8(.)(?:\x77|\x0f\x87)", back, re.S)) + list(
            re.finditer(rb"\x3d(....)(?:\x77|\x0f\x87)", back, re.S)
        )
        if not mb:
            continue
        mlast = max(mb, key=lambda x: x.start())
        raw = mlast.group(1)
        bound = raw[0] if len(raw) == 1 else struct.unpack("<I", raw)[0]
        if bound > 2000:
            continue
        pre = back[: mlast.start()]
        if pre.endswith(b"\x48"):  # dec eax
            bias = 1
        else:
            ms = re.search(rb"\x83\xe8(.)$", pre, re.S)  # sub eax, imm8
            if ms:
                bias = ms.group(1)[0]
            else:
                ms = re.search(rb"\x2d(....)$", pre, re.S)  # sub eax, imm32
                if ms:
                    bias = struct.unpack("<I", ms.group(1))[0]
        # byte-table indirection: movzx eax, byte ptr [eax + bt] = 0F B6 80 imm32
        bt = None
        mbt = re.search(rb"\x0f\xb6\x80(....)$", pre + b"", re.S)
        tail = img[jva - BASE - 7: jva - BASE]
        if tail[:3] == b"\x0f\xb6\x80":
            bt = struct.unpack_from("<I", tail, 3)[0]
        entries = {}
        ok = True
        for i in range(bound + 1):
            idx = img[bt - BASE + i] if bt else i
            try:
                tgt = u32(table + 4 * idx)
            except struct.error:
                ok = False
                break
            name = case_name(tgt)
            if name:
                entries[i + bias] = name
        if not ok or len(entries) < 2:
            continue
        names = list(entries.values())
        if filt and not any(filt.lower() in n.lower() for n in names):
            continue
        print(f"== switch at {jva:08X} table {table:08X} bias {bias} bound {bound}")
        for k in sorted(entries):
            print(f"  {k:#06x} {entries[k]}")


if __name__ == "__main__":
    main()
