# The module re.
import re
m = re.match(r"(\w+) (\w+)", "Isaac Newton, physicist")
print(m, m.group(), m.group(0), m.group(1), m.group(2), m.group(1, 2), m[1], m.groups())
print(re.findall(r"\d+", "a1b22c333"), re.findall(r"(\w)(\d)", "a1 b2 c3"), re.findall(r"x(\d)", "x1x2"))
for name, value in re.findall(r"(\w+)=(\w*)", "a=1 b= c=33"):
    print(name, value)
print(re.sub(r"(\w+) (\w+)", r"\2 \1", "hello world"), re.sub("a", lambda m: m.group().upper(), "banana", count=2))
print(re.split(r"[,;]\s*", "a, b;c"), re.split(r"(a)|b", "xayb"), re.subn("x*", "-", "abxd"))
p = re.compile(r"(?P<year>\d{4})-(?P<month>\d\d)", re.I | re.M)
print(p, p.flags, p.groups, p.pattern)
for m in p.finditer("2024-01 und 2025-12"):
    print(m.group("year"), m["month"], m.groupdict(), m.span("month"), m.start(), m.end(1), m.lastindex, m.lastgroup)
print(p.search("nix"), re.fullmatch("a+", "aaa"), re.fullmatch("a|ab", "ab"), re.escape("a.b*c-d é"))
try:
    re.compile("a(b")
except re.error as e:
    print(e, e.pos, e.msg, e.pattern, e.lineno)
try:
    m.group(7)
except IndexError as e:
    print(e)
P = r"(\w+)@(\w+)"
def addresses():
    q = P + r"\.com"
    for user, host in re.findall(q, "me@here.com you@there.com"):
        print(user, host)
addresses()
print(re.I, re.I | re.M, repr(re.X), re.search("É(.)", "xé\n", re.I | re.S), re.findall(r"\w+", "Ünïcödé ৪৫ हिन्दी 漢字"))
print(isinstance(p, re.Pattern), type(p), type(m), m.expand(r"\g<month>/\1"))

from re import compile as build, IGNORECASE, findall, error

# Patterns that are not constants.
def count(pattern, text):
    return len(re.findall(pattern, text))
print(count("a|b", "abcab"), count(r"\d", "1a2"))
words = ["cat", "dog"]
print(re.sub("|".join(words), "pet", "cat and dog"), re.findall("|".join(words), "dogcat"))
# Flags.
flags = 0
for f in [re.I, re.M]:
    flags |= f
print(re.findall("^a", "a\nA", flags), findall("^a", "A", IGNORECASE))
verbose = re.compile(r"""
    (\d+)   # a number (whole)
    \s*
    ([a-z]+) # unit (short)
""", re.VERBOSE | re.IGNORECASE)
for n, unit in verbose.findall("10 KM, 5 mi"):
    print(int(n) * 2, unit)
print(re.compile("a", re.A).flags, re.compile("(?is)a").flags, re.I == 2, re.I & re.M, bool(re.I & re.I))
# A tokenizer.
TOKENS = [("NUMBER", r"\d+(?:\.\d*)?"), ("ID", r"[A-Za-z_]\w*"), ("OP", r"[+\-*/=()]"), ("SKIP", r"\s+"), ("BAD", r".")]
scanner = re.compile("|".join(f"(?P<{name}>{pattern})" for name, pattern in TOKENS))
for m in scanner.finditer("x1 = 3.5*(y - 2)?"):
    kind = m.lastgroup
    if kind != "SKIP":
        print(kind, m.group(), m.start(), end="; ")
print()
def scan(text):
    at = 0
    p = re.compile(r"\s*(\w+|\S)")
    while True:
        m = p.match(text, at)
        if m is None:
            return
        yield m.group(1)
        at = m.end()
print(list(scan("a + bc*d  ")))
class Log:
    LINE = re.compile(r"(?P<level>[A-Z]+): (?P<text>.*)")
    def __init__(self, line):
        self.match = self.LINE.fullmatch(line)
    def level(self):
        if self.match:
            return self.match["level"]
        return "?"
print(Log("INFO: x").level(), Log("nope").level())
if (m := re.search(r"(\d+)-(\d+)?", "tel 12-")) is not None:
    print(m.groups(), m.groups(""), m.groups("0"), m.group(2) is None, m.span(2), int(m[1]) + 1)
    a, b = m.groups()
    print(a, b)
def double(m):
    return str(int(m.group()) * 2)
print(re.sub(r"\d+", double, "a1b22"), re.sub(r"(?P<x>a)", r"[\g<x>\g<0>\1]\n", "ba"), re.sub("a", r"\\", "a"), re.subn(r"\b", "|", "ab cd", count=2))
print(re.sub("(a)|b", r"<\1>", "ab"), re.sub("", "-", "é漢"), re.sub("漢", "x", "é漢字漢", count=1))
print(re.split(r"\s+", " a b "), re.split("(,)(;)?", "a,b,;c"), re.split("x", "axbxc", maxsplit=1), re.split("", "ab"), re.split(r"(\s)", "a b"))
p = build("a(b)?")
print(p.split("xaby"), p.match("ab", 1), p.match("xab", 1).span(), p.search("abab", 1, 3), p.fullmatch("xabx", 1, 3).pos, p.fullmatch("xab", 1).endpos)
q: re.Pattern = re.compile("z+")
print(q.findall("zazz"), p == re.compile("a(b)?"), p == q, p != q, len({p, re.compile("a(b)?")}), {q: 1}[q])
for pattern in ["*a", "a**", "[b-a]", "(?P<n>a)(?P<n>b)", "a{3,2}", "(?<=a+)b", r"\q", "(", ")", "[a", "(?P<1>a)", r"(a)\2", "a\n(", "(?z)", "x(?i)"]:
    try:
        re.compile(pattern)
        print("fine")
    except error as e:
        print(repr(pattern), e, e.pos, e.colno)
for template in [r"\2", r"\g<n>", r"\q", r"\g<", "\\"]:
    try:
        print(re.sub("(a)", template, "a"))
    except (re.PatternError, IndexError) as e:
        print(type(e).__name__, e)
def h(m: re.Match) -> str:
    return m.string[m.start():]
print(h(re.search("b", "abc")), re.search("b", "abc").re.pattern)
groups = {m.group(1): len(m.group(2)) for m in re.finditer(r"(\w)=(\w*)", "a=bc d=")}
print(groups, [m.group() for m in re.finditer("a*", "baac")], re.search("(a+)+$", "a" * 12 + "b"))
print(re.match(r"(?i)straße|ǆ", "STRAßE"), re.findall(r"(\w)\1", "aabbc"), re.search(r"^b$", "a\nb\n", re.M).span())
print(re.escape("a+b (c)\n"), re.fullmatch(re.escape("x.y*"), "x.y*") is not None, repr(re.compile("ab" * 200))[:20], len(repr(re.compile("ab" * 200))))
print(re.match("a" * 60, "a" * 60), f"{re.I!r}", str(re.S))
try:
    re.compile(p, re.I)
except ValueError as e:
    print(e)
try:
    m["zz"]
except IndexError as e:
    print(e)
# The numbers of the named groups, which cannot be changed.
p = re.compile(r"(?P<b>x)(y)(?P<a>z)(?P<c>w(?P<d>q))?")
g = p.groupindex
print(g, repr(g), [g], f"{g} {g!r}", type(g).__name__, p.match("xyz").re.groupindex)
print(g["a"], "a" in g, "zz" in g, len(g), list(g), list(reversed(g)), g.get("d"), g.get("zz"), g.get("zz", 0) + 1)
print(g.keys(), g.values(), g.items(), dict(g), dict(p.groupindex), isinstance(g, dict))
print(g == p.groupindex, g is p.groupindex, g == {"d": 5, "c": 4, "b": 1, "a": 3}, {"b": 1} == g, g != {}, g == 1)
changed = g.copy()
changed["n"] = 9
print(changed, g, [name for name in p.groupindex], [f"{name}={i}" for name, i in p.groupindex.items()])
try:
    g["zz"]
except KeyError as e:
    print(repr(e))
g = re.compile("(a)").groupindex
print(g, repr(g), len(g), bool(g), list(g), dict(g), g.get("x", 0) + 1, g == {})
