# collections.defaultdict and OrderedDict
from collections import defaultdict, OrderedDict, deque
d = defaultdict(list)
for k, v in [("a", 1), ("b", 2), ("a", 3)]:
    d[k].append(v)
print(d, d["a"], len(d), "q" in d, d.get("q"), dict(d), isinstance(d, dict))
n = defaultdict(int)
for ch in "hello":
    n[ch] += 1
print(n, sorted(n.items()), max(n.values()))
s = defaultdict(set)
s[1].add("x"); s[1].add("x"); s[2]
print(dict(s), list(s))
nested = defaultdict(lambda: defaultdict(int))
nested["x"]["y"] += 5; nested["x"]["z"] += 1
print({k: dict(v) for k, v in nested.items()}, nested["x"]["y"])
f = defaultdict(lambda: "none", {"a": "b"})
print(f["a"], f["c"], sorted(f), f == {"a": "b", "c": "none"})
for key in d: print(key, sum(d[key]))
q = defaultdict(deque); q["a"].append(1); q["a"].appendleft(0); print(q["a"], q.pop("a"), len(q))
fl = defaultdict(float); fl["x"] += 1.5; print(fl["x"], fl["y"], str(fl)[:26])
o = OrderedDict()
o["b"] = 1; o["a"] = 2; o["c"] = 3
print(o, list(o), o["a"])
o.move_to_end("b"); print(list(o)); o.move_to_end("c", last=False); print(list(o.keys()))
print(o.popitem(), o.popitem(last=False), o, list(reversed(o)))
print(OrderedDict([(1, 2), (3, 4)]) == OrderedDict([(3, 4), (1, 2)]), OrderedDict([(1, 2), (3, 4)]) == {3: 4, 1: 2})
class LRU:
    def __init__(self, size):
        self.size = size; self.data = OrderedDict()
    def get(self, k):
        if k not in self.data: return -1
        self.data.move_to_end(k)
        return self.data[k]
    def put(self, k, v):
        self.data[k] = v; self.data.move_to_end(k)
        if len(self.data) > self.size: self.data.popitem(last=False)
l = LRU(2); l.put("a", 1); l.put("b", 2); l.get("a"); l.put("c", 3); print(l.get("b"), l.get("a"), l.data)
plain = {"k": [9]}; plain.update(d); print(plain)
print(d | {"m": [1]}, d.keys(), d.values()); d.clear(); print(d, bool(d))
