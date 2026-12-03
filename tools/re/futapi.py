"""Extract the JSON shape of every FUT (CardsDLL) reply parser.

The DLL's parsers all work the same way: a tokenizer, one global key table
(`cards.keys()`), and a per-object switch on the key index. This walks that
switch once per key index (a tiny interpreter for the dispatch code only),
then classifies each handler by which token field it reads:

    token+0x90 int      token+0x98 string      token+0xA0 bool

A handler that pulls more tokens is an array or object; keys switched on
inside it, or inside a function it calls, are its children.

Usage:
    python futapi.py                 all response classes
    python futapi.py <name-filter>   matching classes only
    python futapi.py @<hex-addr>     one parser function
"""
import os
import re
import struct
import sys

from cards import BASE, KEYS, cstr, img, md, refs, u32

LOOKUP, SKIP, NEXT = 0x10055330, 0x10055260, 0x1014C860
NAMEKEY = 0x1005BE50  # second lookup: key index from a name string
LOOKUPS = (hex(LOOKUP), hex(NAMEKEY))
TEXT_END = 0x1015C000
BASE_PARSER = 0x100421F0  # the abstract response's parser
NKEYS = 559
TOKEN_FIELDS = {0x90: "int", 0x94: "int", 0x98: "string", 0xA0: "bool"}
REG32 = {"eax", "ebx", "ecx", "edx", "esi", "edi"}


def keyname(i):
    return cstr(u32(KEYS + 4 * i))


def decode(a):
    return next(md.disasm(img[a - BASE:a - BASE + 16], a), None)


def func_end(start):
    """Instructions of the function at `start` (ends at int3 padding)."""
    out, a = [], start
    while a < TEXT_END and len(out) < 6000:
        if img[a - BASE] == 0xCC:
            break
        i = decode(a)
        if i is None:  # jump tables embedded after the code
            break
        out.append(i)
        a += i.size
    return out


def mem_operand(s):
    """('ebp', -0x10c) for 'dword ptr [ebp - 0x10c]', else None."""
    m = re.search(r"\[(e[a-z]{2})(?: ([+-]) (0x[0-9a-f]+|\d+))?\]", s)
    if not m:
        return None
    off = int(m.group(3), 0) if m.group(3) else 0
    return m.group(1), -off if m.group(2) == "-" else off


def dispatch(start, key, keyvar, keyreg=None):
    """Follow the switch for `key`; return the first address that is not
    dispatch code."""
    # eax: token type from the lookup, anything but null (6)
    regs = {keyreg: key} if keyreg else {"eax": 1}
    flags = None
    a = anchor = start  # anchor: where the code after the last decision begins
    for _ in range(80):
        i = decode(a)
        if i is None:
            return anchor
        m, ops = i.mnemonic, [o.strip() for o in i.op_str.split(",")]
        nxt = a + i.size

        def value(o):
            if o in regs:
                return regs[o]
            if re.fullmatch(r"-?(0x[0-9a-f]+|\d+)", o):
                return int(o, 0)
            if o.startswith("dword ptr") and mem_operand(o) == keyvar:
                return key
            return None

        if m == "add" and ops[0] == "esp":
            pass
        elif m == "nop" or (m == "lea" and ops[1] in (f"[{ops[0]}]",)):
            pass
        elif m == "mov" and ops[0] in REG32:
            v = value(ops[1])
            if v is None:
                return anchor
            regs[ops[0]] = v
        elif m == "lea" and ops[0] in REG32:
            mem = mem_operand(ops[1])
            if mem and mem[0] in regs:
                regs[ops[0]] = regs[mem[0]] + mem[1]
            else:  # setting up an argument, not part of the decision
                regs.pop(ops[0], None)
        elif m in ("sub", "add", "dec", "inc") and ops[0] in REG32 and ops[0] in regs:
            amount = 1 if m in ("dec", "inc") else value(ops[1])
            if amount is None:
                return anchor
            before = regs[ops[0]]
            regs[ops[0]] = before - amount if m in ("sub", "dec") else before + amount
            flags = (regs[ops[0]], 0)
        elif m == "cmp":
            x, y = value(ops[0]), value(ops[1])
            if x is None or y is None:
                return anchor
            flags = (x, y)
        elif m == "test" and ops[0] == ops[1] and ops[0] in regs:
            flags = (regs[ops[0]], 0)
        elif m == "movzx" and ops[0] in REG32:
            t = re.search(r"\[(e[a-z]{2}) \+ (0x[0-9a-f]+)\]", ops[1])
            if not t or t.group(1) not in regs:
                return anchor
            at = int(t.group(2), 16) + regs[t.group(1)] - BASE
            if not 0 <= at < len(img):
                return anchor
            regs[ops[0]] = img[at]
        elif m == "jmp":
            t = re.search(r"\[(e[a-z]{2})\*4 \+ (0x[0-9a-f]+)\]", i.op_str)
            if t:
                if t.group(1) not in regs:
                    return anchor
                slot = int(t.group(2), 16) + 4 * regs[t.group(1)]
                if not 0 <= slot - BASE < len(img) - 4:
                    return anchor
                nxt = u32(slot)
            else:
                nxt = int(i.op_str, 16)
            anchor = nxt
        elif m.startswith("j"):
            if flags is None:
                return anchor
            x, y = flags
            ux, uy = x & 0xFFFFFFFF, y & 0xFFFFFFFF
            taken = {
                "je": x == y, "jne": x != y, "jg": x > y, "jge": x >= y,
                "jl": x < y, "jle": x <= y, "ja": ux > uy, "jae": ux >= uy,
                "jb": ux < uy, "jbe": ux <= uy,
            }.get(m)
            if taken is None:
                return anchor
            if taken:
                nxt = int(i.op_str, 16)
            anchor = nxt
        else:
            return anchor
        a = nxt
    return anchor


class Site:
    """One key switch: the code after one call to a key lookup."""

    def __init__(self, ins, n):
        self.at = ins[n].address
        after = self.at + ins[n].size
        keyreg = None
        if ins[n].op_str == hex(NAMEKEY):
            # token is in a register; the key moves from eax into `keyreg`
            self.keyvar, self.token = None, ("esi", 0)
            for x in ins[n + 1:n + 10]:
                if x.mnemonic == "mov" and x.op_str.endswith(", eax"):
                    keyreg = x.op_str.split(",")[0]
                if x.mnemonic == "je":
                    after = x.address + x.size
                    break
            keyreg = keyreg or "eax"
        else:
            leas = [mem_operand(x.op_str) for x in ins[max(0, n - 8):n] if x.mnemonic == "lea"]
            leas = [v for v in leas if v and v[0] in ("ebp", "esp", "esi", "edi", "ebx")]
            # pushes: token first, then &keyvar (pushed last, so it is first arg)
            self.keyvar = leas[-1] if leas else ("ebp", -4)
            self.token = leas[-2] if len(leas) > 1 else None
        self.handlers = {}
        targets = {k: dispatch(after, k, self.keyvar, keyreg) for k in range(NKEYS)}
        counts = {}
        for t in targets.values():
            counts[t] = counts.get(t, 0) + 1
        default = max(counts, key=counts.get)
        # a "switch" taking most of the key table is a range test, not fields
        if len(targets) - counts[default] > 120:
            targets = {}
        for k, t in targets.items():
            if t != default:
                self.handlers[k] = t
        self.default = default


def calls_in(block):
    return [int(i.op_str, 16) for i in block if i.mnemonic == "call" and i.op_str.startswith("0x")]


def handler_block(by_addr, start, stops):
    """Instructions of one case, up to an unconditional exit or the next case."""
    out, a, seen = [], start, set()
    while a in by_addr and a not in seen and len(out) < 400:
        seen.add(a)
        i = by_addr[a]
        out.append(i)
        if i.mnemonic.startswith("ret"):
            break
        if i.mnemonic == "jmp":
            break
        a += i.size
        if a in stops:
            break
    return out


def has_lookup(fn, depth=0, seen=None):
    seen = seen or set()
    if fn in seen or not BASE < fn < TEXT_END or fn in (LOOKUP, NAMEKEY, SKIP, NEXT):
        return False
    seen.add(fn)
    called = calls_in(func_end(fn))
    return LOOKUP in called or NAMEKEY in called or (depth < 1 and any(has_lookup(c, depth + 1, seen) for c in called))


def classify(block, token):
    types = []
    for i in block:
        for op in i.op_str.split(","):
            mem = mem_operand(op)
            if not mem or not token:
                continue
            if mem[0] == token[0]:
                field = TOKEN_FIELDS.get(mem[1] - token[1])
                if field and field not in types:
                    types.append(field)
    if not types:
        # token passed in a register: match the bare field offsets
        for i in block:
            m = re.search(r"\[e(?:si|di|bx|ax|cx|dx) \+ (0x9[0-9a-f]|0xa0)\]", i.op_str)
            if m:
                field = TOKEN_FIELDS.get(int(m.group(1), 16))
                if field and field not in types:
                    types.append(field)
    return "/".join(types)


def parse_function(fn, depth=0, seen=None):
    """[(key, type, children)] for every switch in the function."""
    seen = seen or set()
    if fn in seen or depth > 5:
        return []
    seen = seen | {fn}
    ins = func_end(fn)
    by_addr = {i.address: i for i in ins}
    sites = [Site(ins, n) for n, i in enumerate(ins)
             if i.mnemonic == "call" and i.op_str in LOOKUPS]
    if not sites:
        out = []
        for c in dict.fromkeys(calls_in(ins)):
            if has_lookup(c):
                out += parse_function(c, depth + 1, seen)
        return out

    # a switch that sits inside another switch's handler is its child
    case_starts = sorted({t for s in sites for t in s.handlers.values()} | {s.default for s in sites})
    owner = {}
    for s in sites:
        before = [(t, p, k) for p in sites if p is not s for k, t in p.handlers.items() if t <= s.at]
        if before:
            t, p, k = max(before, key=lambda x: x[0])
            if t > p.at or p.at < s.at:
                owner[s.at] = (p.at, k)

    def render(site):
        stops = set(case_starts)
        rows = []
        for k, t in sorted(site.handlers.items()):
            block = handler_block(by_addr, t, stops - {t})
            children = []
            for s in sites:
                if owner.get(s.at) == (site.at, k):
                    children += render(s)
            for c in dict.fromkeys(calls_in(block)):
                if c not in (LOOKUP, NAMEKEY, SKIP, NEXT) and has_lookup(c):
                    children += parse_function(c, depth + 1, seen)
            kind = classify(block, site.token)
            words = [cstr(int(x.op_str, 16)) for x in block
                     if x.mnemonic == "push" and x.op_str.startswith("0x101")]
            words = [w for w in words if w and w != "FUT String"]
            if words:
                kind += f" {{{', '.join(words[:12])}}}"
            if NEXT in calls_in(block):
                kind = (kind + " " if kind else "") + "[nested]"
            rows.append((keyname(k) or f"#{k}", kind or "?", children))
        return rows

    out = []
    for s in sites:
        if s.at not in owner:
            out += render(s)
    return out


def vtable_writes(ins):
    """Parsers (vtable slot 1) of every vtable these instructions install."""
    out = []
    for x in ins:
        m = re.match(r"dword ptr \[e[a-z]{2}\], (0x101[0-9a-f]{5})$", x.op_str)
        if x.mnemonic == "mov" and m:
            f = u32(int(m.group(1), 16) + 4)
            if BASE < f < TEXT_END and f != BASE_PARSER:
                out.append(f)
    return out


def response_classes():
    names = sorted({m.group().decode() for m in re.finditer(rb"RS4:Fut[A-Za-z0-9]*|RS4:PAF[A-Za-z0-9]*", img)})
    out = []
    for name in names:
        parser = None
        for _, at, _f in refs(name):
            # the factory: from the name push to its return
            body, a = [], at - 1
            for _n in range(60):
                i = decode(a)
                if i is None or i.mnemonic == "int3":
                    break
                body.append(i)
                if i.mnemonic.startswith("ret"):
                    break
                a = int(i.op_str, 16) if i.mnemonic == "jmp" and i.op_str.startswith("0x") else a + i.size
            direct = vtable_writes(body)
            inner = []
            for c in calls_in(body):
                ctor = func_end(c)[:60]
                inner += vtable_writes(ctor)[-1:]
            found = direct or inner
            if found:
                parser = found[-1]
                break
        out.append((name[4:], parser))
    return out


def dump(rows, indent=1):
    for name, kind, children in rows:
        print(f"{'  ' * indent}{name}: {kind}")
        dump(children, indent + 1)


def tree(rows, depth=0):
    for name, kind, children in rows:
        yield f"{'  ' * depth}{name}: {kind}"
        yield from tree(children, depth + 1)


def call_table():
    for n in range(84):
        a = 0x10188068 + 24 * n
        yield n, cstr(u32(a)), cstr(u32(0x10165840 + 8 * u32(a + 4)))


def markdown():
    classes = response_classes()
    item_fields = ("attributeList", "cardsubtypeid", "contract", "discardValue", "fitness")
    item = None
    out = [
        "# FUT 13 web API (extracted from CardsDLL)",
        "",
        "Generated by `python tools/re/futapi.py --markdown`; don't edit by hand.",
        "Key names and value types come from each reply parser's own switch.",
        "Nesting is inferred from the code, so treat a surprising shape as",
        "unconfirmed until it's checked in the disassembly or accepted live.",
        "",
        "## Calls",
        "",
        "`%s` is `game/fifa13`. The web base URL is `FUT_RS4_BASE_URL`.",
        "",
        "| # | Call | Base path |",
        "|---|---|---|",
    ]
    out += [f"| {n} | {name} | `{path}` |" for n, name, path in call_table()]
    out += ["", "## Path suffixes", "", "| Suffix | Builder |", "|---|---|"]
    suffixes = {}
    for m in re.finditer(rb"(?<=\x00)[/?&][A-Za-z0-9_%/?=&.]*(?=\x00)", img[0x15C000:0x182000]):
        va = BASE + 0x15C000 + m.start()
        for ref in re.finditer(re.escape(struct.pack("<I", va)), img[0x1000:0x15C000]):
            suffixes.setdefault(m.group().decode(), []).append(f"0x{BASE + 0x1000 + ref.start():08X}")
    out += [f"| `{k}` | {v[0]} |" for k, v in sorted(suffixes.items())]

    body = []
    for name, parser in classes:
        body += [f"### {name}", ""]
        if not parser:
            body += ["No parser: the reply body is ignored, so `{}` is complete.", ""]
            continue
        lines = list(tree(parse_function(parser)))
        # card items repeat everywhere: list their fields once
        folded, i = [], 0
        while i < len(lines):
            ind = len(lines[i]) - len(lines[i].lstrip())
            if lines[i].lstrip().startswith("attributeList:"):
                j, block = i, []
                while j < len(lines) and len(lines[j]) - len(lines[j].lstrip()) >= ind:
                    block.append(lines[j][ind:])
                    j += 1
                    if block[-1].lstrip().startswith("training:"):
                        break
                if block[-1].startswith("training:"):
                    item = item or block
                    folded.append(" " * ind + "<item>")
                    i = j
                    continue
            folded.append(lines[i])
            i += 1
        body += [f"Parser `0x{parser:08X}`.", ""]
        body += (["```", *folded, "```", ""] if folded else ["No keys found by the extractor.", ""])
    out += ["", "## Card item (`<item>`)", "", "```", *(item or []), "```", "", "## Replies", ""]
    return chr(10).join(out + body) + chr(10)


def main():
    arg = sys.argv[1] if len(sys.argv) > 1 else ""
    if arg == "--markdown":
        path = os.path.join(os.path.dirname(__file__), '..', '..', 're_notes', 'fut_web_api.md')
        open(path, 'w', encoding='utf-8', newline=chr(10)).write(markdown())
        print("wrote", path)
        return
    if arg.startswith("@"):
        dump(parse_function(int(arg[1:], 16)))
        return
    for name, parser in response_classes():
        if arg.lower() not in name.lower():
            continue
        print(f"== {name} " + (f"(parser {parser:08X})" if parser else "(parser not found)"))
        if parser:
            dump(parse_function(parser))


if __name__ == "__main__":
    main()
