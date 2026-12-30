# Unpacking in lists, dicts, sets and tuples, and of iterators.
xs = [1, 2]
t = (3, "x")
print([0, *xs, 3], [*xs], [*xs, *t], [*range(3)], [*"ab", "c"], [*{"k": 1}])
print((*xs, 3), (*t, 4), (*xs,), {*xs, 5, 1}, [*[], 1])
d = {"a": 1}
e = {"b": 2.5}
print({**d, "b": 2}, {"a": 0, **d}, {**d}, {**d, **e}, {"z": 0, **d, "y": 1, **{"q": 4}})
print(d | {"c": 3}, d)
n = {**d}
n["new"] = 9
print(d, n)
for x in [1, *xs]:
    print(x, end=" ")
print()
def tree(n):
    return [n, *tree(n - 1)] if n else []
print(tree(3))
def quick(v):
    if not v:
        return []
    p, *rest = v
    return [*quick([x for x in rest if x < p]), p, *quick([x for x in rest if x >= p])]
print(quick([3, 1, 2, 5, 4]))
rows = [(1, 2), (3, 4), (5, 6)]
print(list(zip(*rows)), [list(c) for c in zip(*[[1, 2, 3], [4, 5, 6]])])
names, ages = zip(*[("ann", 3), ("bob", 5)])
print(names, ages)
for a, b, c in zip(*rows):
    print(a + b + c)
print(["".join(c) for c in zip(*["abc", "def"])], list(zip(*[iter([1, 2, 3])])))
xs = [3, 1, 2]
print(max(*xs), min(*xs), max(*(4, 5)), min(*"hello"))
try:
    print(max(*[1][:]))
except TypeError as error:
    print(error)
a, b = map(int, "3 4".split())
c, *d = (x * x for x in range(5))
e, f = {"k": 1, "l": 2}.values()
g, h = zip([1, 2], "ab")
i, j = reversed([7, 8])
print(a, b, c, d, e, f, g, h, i, j)
from itertools import count
try:
    p, q = count()
except ValueError as error:
    print(error)
try:
    p, q = iter([1])
except ValueError as error:
    print(error)
