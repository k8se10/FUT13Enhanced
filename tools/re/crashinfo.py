"""Summarise a crash dump offline: exception, registers, module of each
address and the likely call stack (return addresses found on the stack).

Usage: python crashinfo.py <dump> [stack-bytes]
"""
import struct
import sys

from mdmp import Dump, x86_context


def main():
    d = Dump(sys.argv[1])
    depth = int(sys.argv[2], 0) if len(sys.argv) > 2 else 0x3000

    def where(a):
        for base, size, name in d.modules:
            if base <= a < base + size:
                return f"{name.split(chr(92))[-1]}+{a - base:#x}"
        return None

    tid, code, addr, params, ctx = d.exception
    regs = x86_context(ctx)
    print(f"thread {tid:#x} code {code:#010x} at {addr:#010x} ({where(addr)}) params {[hex(p) for p in params]}")
    print("regs:", {k: hex(v) for k, v in regs.items()} if isinstance(regs, dict) else regs)
    esp = regs["esp"] if isinstance(regs, dict) else regs.esp
    raw = d.read(esp, depth) or b""
    print("stack (return addresses):")
    for off in range(0, len(raw) - 3, 4):
        v = struct.unpack_from("<I", raw, off)[0]
        w = where(v)
        if not w:
            continue
        before = d.read(v - 7, 7) or b""
        is_call = (len(before) == 7 and (before[2] == 0xE8 or before[5] == 0xFF or before[4] == 0xFF
                   or before[1] == 0xFF or before[0] == 0xFF))
        if is_call:
            print(f"  esp+{off:#06x}  {v:#010x}  {w}")
    for base, size, name in d.modules:
        if "cards" in name.lower() or "fifa13" in name.lower():
            print("module", name, hex(base), hex(size))


if __name__ == "__main__":
    main()
