# same function
from collections import Counter, defaultdict, OrderedDict
def show(d):
    for k in sorted(d): print(k, d[k], end=" ")
    print(len(d), dict(d))
c = Counter("aab"); d = defaultdict(list); d["x"].append(1); show(c); show(d); show({"q": 2})

# returns
from collections import Counter, defaultdict
def make(kind):
    if kind: return Counter("aab")
    return Counter("xyz")
def group(words):
    d = defaultdict(list)
    for w in words: d[len(w)].append(w)
    return d
def count(words):
    d = defaultdict(int)
    for w in words: d[w] += 1
    return d
def longest(d): return max(d, key=lambda k: len(d[k]))
def most(d): return sorted(d.items(), key=lambda p: (-p[1], p[0]))
print(make(1), group(["a", "bb", "cc"]), count("abca"), longest(group(["a", "bb", "cc"])), most(count("abca")), most(make(0)))
def items(d): return list(d.items())
print(items(group(["a"])), items(count("aa")), items(make(1)))

# param class
from collections import defaultdict, Counter
def add(d, k, v): d[k].append(v)
def inc(d, k): d[k] += 1; return d
a = defaultdict(list); add(a, 1, 2); b = defaultdict(int); inc(b, "x"); c = Counter(); inc(c, "x"); inc(c, "x")
print(a, b, c, inc(defaultdict(int), 5))
def both(x): x.update({"z": 9}); return x
print(both(Counter("z")), both(defaultdict(int)), both({"a": 1}))

# together
from collections import Counter, defaultdict
def merge(a, b):
    for k, v in b.items(): a[k] += v
    return a
print(merge(Counter("ab"), Counter("bc")), merge(defaultdict(int), Counter("bc")), merge(Counter("q"), {"q": 3}), merge(defaultdict(list), {"x": [1]}))
for d in (Counter("ab"), Counter("bb")): print(d.most_common(1))
l = [Counter("ab"), Counter("cc")]; print(sum(l, Counter()), l[0] + l[1])
t = (Counter("ab"), defaultdict(list)); t[1]["k"].append("v"); print(t)

# chainmap
from collections import ChainMap
a = {"x": 1}; b = {"x": 2, "y": 3}; c = ChainMap(a, b); print(c["x"], c["y"], c, len(c), list(c), c.get("q", 0), "y" in c, dict(c)); c["z"] = 5; print(a, c.maps, c.parents, c.new_child({"n": 1}), c.new_child(x=9)["x"])
del c["x"]; print(c["x"]); 
try: del c["y"]
except KeyError as e: print(e)
try: c["nope"]
except KeyError as e: print(repr(e))
print(c.pop("z"), c.items(), sorted(c.keys()), list(c.values()), c == ChainMap({}, b))

# nested defaultdict
from collections import defaultdict, Counter
d = defaultdict(lambda: defaultdict(int)); d["a"]["b"] += 1; print(d["a"]["b"])
e = defaultdict(Counter); e["x"]["y"] += 1; print(e["x"], dict(e["x"]))

# two copies f g
from collections import Counter, defaultdict
def g(d): return d
def f(d): return g(d)
a = defaultdict(list); b = Counter("aab")
x = f(a); y = f(b)
x[1].append(2); y["q"] += 1
print(x, y, a, b)

# box
from collections import Counter, defaultdict
def f(d): return [d]
a = defaultdict(list); b = Counter("aab")
x = f(a); y = f(b)
x[0][1].append(2); y[0]["q"] += 1
print(x, y)
