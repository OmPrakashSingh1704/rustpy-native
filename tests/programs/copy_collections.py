import copy
from collections import deque, Counter, OrderedDict, defaultdict, ChainMap
d = deque([[1], [2]], maxlen=3); d.appendleft([0])
a = copy.copy(d); b = copy.deepcopy(d); d[0].append(5); d.append([9]); print(d, a, b, a.maxlen)
c = Counter("hello"); f = copy.deepcopy(c); c["h"] += 5; print(c, f)
g = defaultdict(list); g["x"].append(1); h = copy.copy(g); g["x"].append(2); h["y"].append(3); print(g, h)
o = OrderedDict(a=[1]); p = copy.copy(o); q = copy.deepcopy(o); o["a"].append(2); o["b"] = [3]; print(o, p, q)
m = ChainMap({"a": 1}, {"b": 2}); n = copy.copy(m); r = copy.deepcopy(m); m["a"] = 5; m.maps[1]["b"] = 6; print(m, n, r)
y = bytearray(b"ab"); z = copy.copy(y); w = copy.deepcopy(y); y.append(99); print(y, z, w)
class D(deque):
    def __init__(self, x): super().__init__(x); self.note = [1]
s = D([1, 2]); t = copy.copy(s); t.append(3); t.note.append(2); print(len(s), len(t), type(t).__name__)
def tell(f):
    try: print(f())
    except (TypeError, RecursionError) as e: print(type(e).__name__, e)
tell(lambda: copy.copy({1: 2}.keys())); tell(lambda: copy.deepcopy([x for x in range(3)]))
tell(lambda: copy.deepcopy([(x for x in "ab")])); tell(lambda: copy.copy(memoryview(b"a"))); tell(lambda: copy.deepcopy([memoryview(b"a")]))
import re, datetime, fractions
P = re.compile("a+"); print(copy.deepcopy([P])[0] is P, copy.deepcopy([datetime.date(2020, 1, 2), datetime.datetime(2020, 1, 2)]), copy.deepcopy([fractions.Fraction(1, 2)]), copy.deepcopy([datetime.timedelta(1)]))
