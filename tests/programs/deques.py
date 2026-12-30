# collections.deque
from collections import deque
import collections
d = deque([1, 2, 3])
d.append(4); d.appendleft(0)
print(d, len(d), d[0], d[-1], d[2], d.pop(), d.popleft(), list(d), 2 in d, 9 in d)
d.extend([7, 8]); d.extendleft([9, 10])
print(d, d.count(2), d.index(7), bool(d), bool(deque([1][1:])))
d.rotate(2); print(d); d.rotate(-3); print(d); d.rotate(); print(d); d.rotate(100); print(d)
d.reverse(); print(d); d[1] = 50; del d[0]; print(d); d.insert(2, 77); d.insert(-1, 78); d.insert(100, 79); print(d)
d.remove(77); print(d, d.copy() == d, d == deque([1]), deque([1, 2]) < deque([1, 3]))
m = deque(maxlen=3)
for i in range(5): m.append(i)
print(m, m.maxlen, d.maxlen); m.appendleft(9); print(m, m + deque([5]), m * 2, deque([1]) * 3)
for f in (lambda: deque([1][1:]).pop(), lambda: deque([1][1:]).popleft(), lambda: d[100], lambda: m.insert(0, 1)):
    try: f()
    except IndexError as e: print(e)
try: d.remove(12345)
except ValueError as e: print(e)
try: d.index(12345)
except ValueError as e: print(e)
try:
    for x in d: d.append(x)
except RuntimeError as e: print(e)
print(sum(d), max(d), sorted(d)[:3], list(reversed(d))[:3], [x * 2 for x in d][:2])
q = collections.deque()
q.append((0, "a"))
while q:
    n, s = q.popleft()
    print(n, s, end=" ")
    if n < 3: q.append((n + 1, s + "b"))
print()
words = deque("abc"); words += ["d"]; print(words, "".join(words))
d.clear(); print(d, len(d))
big = deque(range(1000)); t = 0
while big:
    t += big.popleft() * 2
    if big: t -= big.pop()
print(t)
graph = {"a": ["b", "c"], "b": ["d"], "c": ["d"], "d": []}
def bfs(start):
    seen = {start}; todo = deque([start]); out = []
    while todo:
        node = todo.popleft(); out.append(node)
        for n in graph[node]:
            if n not in seen: seen.add(n); todo.append(n)
    return out
print(bfs("a"))
