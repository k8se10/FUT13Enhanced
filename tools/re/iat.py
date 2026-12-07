"""Names of fifa13.exe's imports by IAT slot, from the memory image.
Usage: python iat.py [slot_hex ...]   (no slots: print all)"""
import struct, sys
img = open(r"D:\FUT 13\dumps\fifa13_mem.bin", "rb").read()
BASE = 0x400000
pe = struct.unpack_from("<I", img, 0x3C)[0]
imp_rva = struct.unpack_from("<I", img, pe + 0x80)[0]
names = {}
d = imp_rva
while True:
    oft, _, _, name_rva, ft = struct.unpack_from("<IIIII", img, d)
    if not name_rva:
        break
    dll = img[name_rva:img.index(b"\0", name_rva)].decode()
    k = 0
    while True:
        t = struct.unpack_from("<I", img, (oft or ft) + 4 * k)[0]
        if not t:
            break
        nm = f"#{t & 0xffff}" if t & 0x80000000 else img[t + 2:img.index(b"\0", t + 2)].decode()
        names[BASE + ft + 4 * k] = f"{dll}!{nm}"
        k += 1
    d += 20
want = [int(a, 16) for a in sys.argv[1:]]
for slot in (want or sorted(names)):
    print(hex(slot), names.get(slot))
