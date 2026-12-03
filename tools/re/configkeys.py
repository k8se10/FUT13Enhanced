"""Find the keys the game reads from each Util::fetchClientConfig map.

Configs are registered under a FourCC handle (e.g. push 'core' with
"OSDK_CORE" at 0x0066EFA1). Reads push the same FourCC next to a key string
(and usually a default). For every `push <fourcc>` in .text, report the
string immediates within a short window around it.

Usage: python configkeys.py
"""
import re
import struct

BASE = 0x400000
IMG = r"D:\FUT 13\dumps\fifa13_mem.bin"
TEXT = (0x401000, 0x401000 + 0x2B34800)

FOURCC = {
    "core": 0x636F7265, "clnt": 0x636C6E74, "nuke": 0x6E756B65, "webo": 0x7765626F,
    "tick": 0x7469636B, "abus": 0x61627573,
}


def main():
    img = open(IMG, "rb").read()

    def cstr(va):
        o = va - BASE
        if not 0 <= o < len(img):
            return None
        e = img.find(b"\0", o, o + 120)
        s = img[o:e]
        return s.decode() if len(s) >= 2 and all(32 <= c < 127 for c in s) else None

    text = img[TEXT[0] - BASE: TEXT[1] - BASE]
    for name, val in FOURCC.items():
        keys = {}
        for m in re.finditer(re.escape(b"\x68" + struct.pack("<I", val)), text):
            at = m.start()
            window = text[max(0, at - 40): at + 40]
            for pm in re.finditer(rb"\x68(....)", window, re.S):
                s = cstr(struct.unpack("<I", pm.group(1))[0])
                if s and not s.startswith("OSDK_") or (s and s.startswith("OSDK_") and s.count("_") > 1 and s not in (
                        "OSDK_ABUSE_REPORTING", "OSDK_XMS_ABUSE_REPORTING")):
                    keys.setdefault(s, set()).add(TEXT[0] + at)
        print(f"== '{name}' ({len(keys)} strings near {name} pushes)")
        for k in sorted(keys):
            print(f"   {k}")


if __name__ == "__main__":
    main()
