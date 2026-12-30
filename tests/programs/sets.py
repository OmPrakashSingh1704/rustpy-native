s = {3, 1, 2, 3}
print(s, len(s), 2 in s, 9 not in s, bool(s), bool(set()), set())
s.add(10)
s.add(1)
s.discard(2)
s.discard(77)
s.remove(3)
print(s, sorted(s), sum(s), min(s), max(s), list(s))
a, b = {1, 2, 3, 4}, {3, 4, 5}
print(a | b, a & b, a - b, a ^ b)
print(a <= b, {3} < b, b >= {5, 4}, a > a, a == {4, 3, 2, 1}, a != b, a.isdisjoint([9]), a.issubset(range(9)))
print(a.union([7, 8], b), a.intersection([1, 9]), a.difference({1}), a.symmetric_difference([1, 100]))
c = a
a |= b
print(c, a is c, len(c))
a -= {1}
a &= {2, 3, 4}
a ^= {4, 50}
print(c)
a.update([1, 2], )
a.difference_update({1})
a.intersection_update([2, 3, 50])
a.symmetric_difference_update([2])
print(a)
words = "the quick brown the lazy dog the end".split()
seen = set()
unique = []
for word in words:
    if word not in seen:
        seen.add(word)
        unique.append(word)
print(unique, len(seen), sorted(seen))
print(sorted(set("mississippi")), len({c for c in "hello"}))
squares = {x * x for x in range(-5, 6) if x}
print(squares, set(range(20)), set([5, 5, 6]))
total = 0
for x in squares:
    total += x
print(total, [x for x in {8, 16, 24}], sorted({1.5, 2.5, 0.25}))
points = {(0, 1), (1, 0), (0, 1)}
points.add((5, 5))
print(points, (1, 0) in points, {(1, None), (2, 3)} if True else set())
m = {None, 1, 5}
print(None in m, len(m), 1 in m, m)
while points:
    points.pop()
print(points)
graph = {1: {2, 3}, 2: {4}, 3: {4}, 4: set()}
graph[4] |= {1}
graph[2].add(9)
print(graph)
def reach(start):
    found = {start}
    todo = [start]
    while todo:
        for near in graph.get(todo.pop()) or set():
            if near not in found:
                found.add(near)
                todo.append(near)
    return found
print(reach(1))
class Group:
    def __init__(self):
        self.members: set[str] = set()
    def join(self, *names):
        self.members |= set(names)
        return self
g = Group().join("x", "y").join("x")
print(len(g.members), sorted(g.members), g.members == {"y", "x"})
t: set[int] = set()
print(t, t.copy(), t == set(), isinstance(t, set), type(t).__name__, f"{t}|")
lists = [{1}, {2, 3}, set()]
print(lists, [len(x) for x in lists], any(lists), all(lists), [{1}] == [{1}])
z = {0.5, 1.0, 3e300, -2.0, float("inf")}
print(z, 1.0 in {1.0, 2.0})
big = set()
for i in range(1000):
    big.add(i * 7919 % 10007)
for i in range(0, 1000, 3):
    big.discard(i * 7919 % 10007)
print(len(big), list(big)[:12], sum(big))
u = {-1, -2, 2 ** 61, -(2 ** 61) + 1, 2 ** 62}
print(u, list(map(str, {1, 2})))
for i, v in enumerate({"only"}):
    print(i, v)
xx = {1, 2}
xx.clear()
print(xx)
