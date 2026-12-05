"""Linear listing of the ActionScript in an Apt movie (EA's AVM1 variant)."""
import struct, sys
a = open(sys.argv[1], "rb").read()
c = open(sys.argv[2], "rb").read()
u32 = lambda d, o: struct.unpack_from("<I", d, o)[0]
i32 = lambda d, o: struct.unpack_from("<i", d, o)[0]
def cstr(d, o):
    return d[o:d.find(b"\0", o)].decode("latin1") if 0 < o < len(d) else "?%X" % o
count, first = u32(c, 0x18), u32(c, 0x1C)
consts = []
for k in range(count):
    t, v = u32(c, first + 8 * k), u32(c, first + 8 * k + 4)
    consts.append(cstr(c, v) if t == 1 else "r%d" % v if t == 4 else bool(v) if t == 5 else struct.unpack("<f", struct.pack("<I", v))[0] if t == 6 else v)
NAMES = {0x04:"nextframe",0x06:"play",0x07:"stop",0x0A:"add",0x0B:"sub",0x0C:"mul",0x0D:"div",0x0E:"eq",0x0F:"lt",0x10:"and",0x11:"or",0x12:"not",0x13:"streq",0x17:"pop",0x18:"toint",
 0x1C:"getvar",0x1D:"setvar",0x20:"settarget2",0x21:"strcat",0x22:"getprop",0x23:"setprop",0x26:"trace",0x30:"random",0x34:"time",0x3A:"delete",0x3B:"delete2",0x3C:"deflocal",0x3D:"callfunc",0x3E:"RETURN",0x3F:"mod",
 0x40:"newobj",0x41:"deflocal2",0x42:"initarray",0x43:"initobj",0x44:"typeof",0x46:"enum",0x47:"add2",0x48:"lt2",0x49:"eq2",0x4A:"tonum",0x4B:"tostr",0x4C:"dup",0x4D:"swap",0x4E:"getmember",0x4F:"setmember",
 0x50:"inc",0x51:"dec",0x52:"callmethod",0x53:"newmethod",0x54:"instanceof",0x55:"enum2",0x56:"pushthis_var",0x58:"pushglobal_var",0x59:"push0",0x5A:"push1",0x5B:"callfunc_pop",0x5C:"callfunc_setvar",0x5D:"callmethod_pop",0x5E:"callmethod_setvar",
 0x60:"bitand",0x61:"bitor",0x62:"bitxor",0x63:"shl",0x64:"shr",0x65:"ushr",0x66:"stricteq",0x67:"gt",0x69:"extends",0x70:"pushthis",0x71:"pushglobal",0x72:"zerovar",0x73:"pushtrue",0x74:"pushfalse",0x75:"pushnull",0x76:"pushundef",0x00:"end"}
def align(p): return (p + 3) & ~3
def run(start):
    p, pool, ends = start, [], []
    K = lambda i: consts[pool[i]] if i < len(pool) else "#%d" % i
    while p < len(a):
        while ends and p >= ends[-1]:
            ends.pop(); print("    " * len(ends) + "}")
        op = a[p]; at = p; p += 1; arg = ""; name = NAMES.get(op)
        if op == 0x88:
            p = align(p); n, off = u32(a, p), u32(a, p + 4); p += 8
            pool = [u32(a, off + 4 * k) for k in range(n)]; name = "constantpool"; arg = n
        elif op == 0x96:
            p = align(p); n, off = u32(a, p), u32(a, p + 4); p += 8
            name = "push"; arg = [consts[u32(a, off + 4 * k)] for k in range(n)]
        elif op in (0x99, 0x9D, 0xB8):
            p = align(p); d = i32(a, p); p += 4
            name = {0x99:"jump",0x9D:"iftrue",0xB8:"iffalse"}[op]; arg = "-> %X" % (p + d)
        elif op in (0x81, 0x87, 0x9F):
            p = align(p); arg = u32(a, p); p += 4; name = {0x81:"gotoframe",0x87:"storereg",0x9F:"gotoframe2"}[op]
        elif op in (0x8C, 0xA1, 0xA4, 0xA6):
            p = align(p); arg = cstr(a, u32(a, p)); p += 4; name = {0x8C:"gotolabel",0xA1:"pushs",0xA4:"getvar:",0xA6:"setvar:"}[op]
        elif op in (0xA5, 0xA7):
            p = align(p); arg = cstr(a, u32(a, p)); p += 4; name = {0xA5:"getmember:",0xA7:"setmember:"}[op]
        elif op == 0x83:
            p = align(p); arg = (cstr(a, u32(a, p)), cstr(a, u32(a, p + 4))); p += 8; name = "geturl"
        elif op in (0x9A,):
            arg = a[p]; p += 1; name = "geturl2"
        elif op == 0x94:
            p = align(p); arg = u32(a, p); p += 4; name = "with"
        elif op == 0x8E:
            p = align(p)
            fname, np = cstr(a, u32(a, p)), u32(a, p + 4); poff, size = u32(a, p + 12), u32(a, p + 16); p += 28
            params = [cstr(a, u32(a, poff + 8 * k + 4)) for k in range(np)]
            print("    " * len(ends) + "%05X function2 %s(%s) {" % (at, fname, ", ".join(params)))
            ends.append(p + size); continue
        elif op == 0x9B:
            p = align(p)
            fname, np, poff, size = cstr(a, u32(a, p)), u32(a, p + 4), u32(a, p + 8), u32(a, p + 12); p += 24
            params = [cstr(a, u32(a, poff + 4 * k)) for k in range(np)]
            print("    " * len(ends) + "%05X function %s(%s) {" % (at, fname, ", ".join(params)))
            ends.append(p + size); continue
        elif op in (0xA2, 0xAE, 0xAF, 0xB0, 0xB1, 0xB2, 0xB3):
            i = a[p]; p += 1; arg = K(i)
            name = {0xA2:"pushc",0xAE:"pushvar",0xAF:"getmember",0xB0:"CALLF_pop",0xB1:"CALLF",0xB2:"CALLM_pop",0xB3:"CALLM"}[op]
        elif op == 0xA3:
            i = struct.unpack_from("<H", a, p)[0]; p += 2; arg = K(i); name = "pushc"
        elif op in (0xB5, 0xB9):
            arg = a[p]; p += 1; name = {0xB5:"pushb",0xB9:"pushreg"}[op]
        elif op == 0xB6:
            arg = struct.unpack_from("<h", a, p)[0]; p += 2; name = "pushw"
        elif op in (0xB7, 0xB4):
            arg = struct.unpack_from("<i" if op == 0xB7 else "<f", a, p)[0]; p += 4; name = "pushl"
        if name is None:
            print("%05X ?? %02X" % (at, op)); return
        if op == 0 and not ends:
            return
        print("    " * len(ends) + "%05X %s %s" % (at, name, arg))
# every constant pool starts a block of class code
p = 0
while True:
    p = a.find(b"\x88", p + 1)
    if p < 0: break
    q = align(p + 1)
    if q + 8 <= len(a):
        n, off = u32(a, q), u32(a, q + 4)
        if 3 < n < 2000 and 0 < off <= len(a) - 4 * n and all(u32(a, off + 4 * k) < count for k in range(min(n, 50))):
            print("=== block at %X" % p); run(p)
