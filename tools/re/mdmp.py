"""Minimal minidump reader: memory ranges (Memory64ListStream) and modules.

Used to read fifa13.exe's in-memory (decrypted) image offline.

    from mdmp import Dump
    d = Dump(path)
    d.read(va, n)       -> bytes (or None where not captured)
    d.image(base, size) -> bytes of a whole module image (zeros for gaps)
    d.modules           -> [(base, size, name)]
"""
import bisect
import mmap
import struct

STREAM_MODULE_LIST = 4
STREAM_MEMORY64_LIST = 9
STREAM_EXCEPTION = 6
STREAM_MEMORY_LIST = 5
STREAM_THREAD_LIST = 3


class Dump:
    def __init__(self, path):
        self.f = open(path, "rb")
        self.m = mmap.mmap(self.f.fileno(), 0, access=mmap.ACCESS_READ)
        sig, ver, nstreams, dir_rva = struct.unpack_from("<4sIII", self.m, 0)
        assert sig == b"MDMP", "not a minidump"
        self.ranges = []  # (va, size, file_offset)
        self.modules = []
        self.exception = None  # (thread_id, code, address, context_bytes)
        self.threads = []  # (thread_id, stack_va, stack_size, stack_rva, context_bytes)
        for i in range(nstreams):
            stype, size, rva = struct.unpack_from("<III", self.m, dir_rva + 12 * i)
            if stype == STREAM_MEMORY64_LIST:
                n, base_rva = struct.unpack_from("<QQ", self.m, rva)
                off = base_rva
                for j in range(n):
                    va, sz = struct.unpack_from("<QQ", self.m, rva + 16 + 16 * j)
                    self.ranges.append((va, sz, off))
                    off += sz
            elif stype == STREAM_MEMORY_LIST:
                n = struct.unpack_from("<I", self.m, rva)[0]
                for j in range(n):
                    va, sz, mrva = struct.unpack_from("<QII", self.m, rva + 4 + 16 * j)
                    self.ranges.append((va, sz, mrva))
            elif stype == STREAM_EXCEPTION:
                tid = struct.unpack_from("<I", self.m, rva)[0]
                code, flags = struct.unpack_from("<II", self.m, rva + 8)
                addr = struct.unpack_from("<Q", self.m, rva + 8 + 16)[0]
                nparams = struct.unpack_from("<I", self.m, rva + 8 + 24)[0]
                params = struct.unpack_from("<15Q", self.m, rva + 8 + 32)[:nparams]
                csize, crva = struct.unpack_from("<II", self.m, rva + 8 + 152)
                self.exception = (tid, code, addr, list(params), bytes(self.m[crva:crva + csize]))
            elif stype == STREAM_THREAD_LIST:
                n = struct.unpack_from("<I", self.m, rva)[0]
                for j in range(n):
                    e = rva + 4 + 48 * j
                    tid = struct.unpack_from("<I", self.m, e)[0]
                    sva, ssz, srva = struct.unpack_from("<QII", self.m, e + 24)
                    csz, crva = struct.unpack_from("<II", self.m, e + 40)
                    self.threads.append((tid, sva, ssz, srva, bytes(self.m[crva:crva + csz])))
            elif stype == STREAM_MODULE_LIST:
                n = struct.unpack_from("<I", self.m, rva)[0]
                for j in range(n):
                    e = rva + 4 + 108 * j
                    base, msize = struct.unpack_from("<QI", self.m, e)
                    name_rva = struct.unpack_from("<I", self.m, e + 20)[0]
                    nlen = struct.unpack_from("<I", self.m, name_rva)[0]
                    name = self.m[name_rva + 4:name_rva + 4 + nlen].decode("utf-16le")
                    self.modules.append((base, msize, name))
        self.ranges.sort()
        self._starts = [r[0] for r in self.ranges]

    def _find(self, va):
        i = bisect.bisect_right(self._starts, va) - 1
        if i >= 0:
            rva, sz, off = self.ranges[i]
            if rva <= va < rva + sz:
                return rva, sz, off
        return None

    def read(self, va, n):
        out = bytearray()
        while n > 0:
            r = self._find(va)
            if not r:
                return None
            rva, sz, off = r
            k = min(n, rva + sz - va)
            out += self.m[off + va - rva: off + va - rva + k]
            va += k
            n -= k
        return bytes(out)

    def image(self, base, size):
        buf = bytearray(size)
        for rva, sz, off in self.ranges:
            lo, hi = max(rva, base), min(rva + sz, base + size)
            if lo < hi:
                buf[lo - base:hi - base] = self.m[off + lo - rva: off + hi - rva]
        return bytes(buf)


def x86_context(ctx):
    """Registers from a 32-bit (WOW64) CONTEXT record."""
    if len(ctx) < 0xCC:
        return None
    names = ["edi", "esi", "ebx", "edx", "ecx", "eax", "ebp", "eip", "cs", "eflags", "esp", "ss"]
    vals = struct.unpack_from("<12I", ctx, 0x9C)
    return dict(zip(names, vals))
