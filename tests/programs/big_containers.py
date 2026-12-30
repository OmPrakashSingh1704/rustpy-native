# Calculated numbers in the same lists and places as others.
from typing import Callable
memo: dict[int, int] = {}
def f(n: int) -> int:
    if n in memo: return memo[n]
    memo[n] = n if n < 2 else f(n - 1) + f(n - 2)
    return memo[n]
print(f(90))
def apply(g: Callable[[int], int], x: int) -> int: return g(x)
print(apply(lambda v: v + 1, 3), apply(abs, -4), apply(len, "abc") if False else 0)
ops = {"add": lambda a, b: a + b, "first": lambda a, b: a}
print(ops["add"](1, 2), ops["first"](3, 4))
grid = [[0] * 3 for _ in range(2)]
grid[0][1] += 5; grid[1] = [1, 2, 3]
print(grid, sum(map(sum, grid)), max(max(r) for r in grid))
x: int = 5
x = x * x
r: list[tuple[int, str]] = [(1, "a")]
r.append((x, "b")); r = sorted(r + [(len(r), "c")])
print(r, dict(r), min(r))
def total(xs):
    t = 0
    for x in xs: t += x
    return t
a = [1, 2, 3]
b = [x * 2 for x in a]
print(total(a), total(b), a + b, a == [1, 2, 3], b == [2, 4, 6])
a = b
print(a)
a.extend([7, 8]); a += [len(b)]
print(a, b)
def pick(flag, xs: list[int], ys: list[int]) -> list[int]:
    return xs if flag else ys
a = [1, 2]
b = [a[0] + 5]
print(pick(True, a, b), pick(False, a, b))
m = [a, b]
m.append([len(a)])
m.append([a[1] * 2])
print(m)
c = a if len(b) > 3 else b
c.append(3)
print(b, c)
class Stack:
    def __init__(self, items: list[int]):
        self.items = items
        self.best = {}
    def push(self, v): self.items.append(v); self.best[v] = len(self.items)
s = Stack([1, 2]); s.push(4); s.push(len("abc") + 1)
t = Stack([x + 1 for x in range(3)]); t.push(9)
print(s.items, t.items, s.best, t.best)
def swap(p): return p[1], p[0]
print(swap((1, 2)), swap((1 + 1, len("a"))))
q = [(0, 1)]
while q:
    d, n = q.pop(0)
    if d < 3: q.append((d + 1, n * 2))
print(d, n)
def partition(xs, lo, hi):
    p = xs[hi]; i = lo
    for j in range(lo, hi):
        if xs[j] < p: xs[i], xs[j] = xs[j], xs[i]; i += 1
    xs[i], xs[hi] = xs[hi], xs[i]
    return i
def sort(xs, lo, hi):
    if lo < hi:
        p = partition(xs, lo, hi); sort(xs, lo, p - 1); sort(xs, p + 1, hi)
v = [5, 3, 8, 1]
sort(v, 0, len(v) - 1); print(v)
def merge(a, b):
    r = []
    while a and b: r.append(a.pop(0) if a[0] < b[0] else b.pop(0))
    return r + a + b
print(merge([1, 4], [2 + 1, 5]))
d = {"a": 1}; e = {"a": d["a"] + 1}
d.update(e); d = e; print(d, e == {"a": 2})
s = {1, 2}; u = {x + 1 for x in s}; print(s | u, s & u, s <= u)
class A:
    def m(self, d=None, *a): 
        if d: d.append(1); return len(d)
class B(A):
    def m(self, d=[1], *a):
        r = d + [2 + len(a)]
        return r
for o in [A(), B()]:
    print(o.m([2, 8, 0]), o.m(d=[len("abc") + 1, 7]))
def find(xs, v):
    for i in range(len(xs)):
        if xs[i] == v: return i + 1
    return None
xs = [5, 6, 7, 8]
for v in [5, 7, 9]:
    n = find(xs, v)
    print(xs[:n], xs[n:], "abcdef"[n:], "abcdef"[:n])
    try: print("ab" * n)
    except TypeError as e: print(e)
    try: print(n * [1, 2])
    except TypeError as e: print(e)
def deep(n):
    return None if n == 0 else 2 ** 70 // n
print(xs[:deep(1)], xs[deep(1):], xs[-deep(2):], xs[deep(0):])
