r = range(2, 20, 3)
print(len(r), r[0], r[-1], r[1:3], 5 in r, 6 in r, r.index(8), r.count(5), r.start, r.stop, r.step)
print(r == range(2, 20, 3), r == range(2, 21, 3), hash(r) == hash(range(2, 20, 3)), list(reversed(r)), sum(r), max(r), sorted(r, reverse=True))
print(range(0), bool(range(0)), bool(range(1)), type(r).__name__, isinstance(r, range), isinstance(5, range))
for i, x in enumerate(r): print(i, x, end=" ")
print()
a, b, c = range(3)
print(a, b, c, [*range(3)], *range(2), tuple(range(3)), set(range(2)))
def f(xs): return [x * 2 for x in xs]
print(f(range(3)), f([1]), f(range(3, 0, -1)))
rows = {"a": range(2), "b": range(1, 3)}
for k, v in rows.items(): print(k, list(v), v)
try:
    r[10]
except IndexError as e: print(e)
try:
    q = range(1, 2, 0)
except ValueError as e: print(e)
print(range)

r = range(5)
print(r)

print(list(range(3)), sum(range(4)), [range(2), range(3)])
