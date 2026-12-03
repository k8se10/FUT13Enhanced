import sys, futapi as f
def show(fn, depth=0, seen=None):
    seen = set() if seen is None else seen
    ins = f.func_end(fn)
    sites = [f.Site(ins, n) for n, i in enumerate(ins) if i.mnemonic == "call" and i.op_str in f.LOOKUPS]
    for s in sites:
        print("  " * depth + f"{fn:08X} switch@{s.at:08X}", {f.keyname(k): hex(t) for k, t in sorted(s.handlers.items(), key=lambda x: x[1])})
    if depth < 3:
        for c in dict.fromkeys(f.calls_in(ins)):
            if c not in seen and f.has_lookup(c):
                seen.add(c); print("  " * depth + f"{fn:08X} calls {c:08X}"); show(c, depth + 1, seen)
for a in sys.argv[1:]:
    print("=====", a); show(int(a, 16))
