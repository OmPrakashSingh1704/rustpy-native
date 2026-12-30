# Errors with tuples and frozensets, which must release everything.

def bad(t):
    a, b = t
    return a
for t in [tuple([[k] for k in range(n)]) for n in (1, 3)]:
    try:
        bad(t)
    except ValueError as e:
        print(e)
try:
    for a, b in [tuple(w) for w in ["xy", "z"]]:
        print(a, b)
except ValueError as e:
    print(e)
try:
    a, b, *c = tuple("x" for _ in range(1))
except ValueError as e:
    print(e)
try:
    print(tuple([1, "a"]) < tuple([1, 2]))
except TypeError as e:
    print(e)
t = (1, "a") if len("ab") > 1 else None
try:
    print(t[int("5")])
except IndexError as e:
    print(e)
class Bad:
    def __init__(self, k): self.k = k
    def __hash__(self): return 1
    def __eq__(self, o): raise ValueError("eq")
try:
    frozenset([Bad(1), Bad(2)])
except ValueError as e:
    print(e)
try:
    s = {1}
    s.update([2], [int("x")])
except ValueError as e:
    print(e, s)
u = tuple([1, 2]) or (3,)
print(u, not u, u if u else 0)
fs = [frozenset([1]).union, {1}.union]
print(fs[0]([2]), fs[1]([3]))
print(sorted([frozenset([2, 3]), frozenset([2])], key=len))
o = None
for i in range(2):
    print(o, o == frozenset([0]))
    o = frozenset([i])
def f(a, b=frozenset()):
    return a in b
print(f(1, frozenset([1])), f(1, {1}))
x: frozenset[int] = frozenset()
y: tuple[int, ...] = ()
print(x, y)
print({1: tuple([1])}, {"a": frozenset([1])}, [frozenset(), frozenset([1])])
print(all(tuple([1, 0])), any(tuple([0, 1])), min(tuple([3, 2])), "-".join(tuple(["a", "b"])))
print(frozenset([1]) | {"a"} == {1, "a"}, {1} == frozenset([1]), {1} != frozenset([2]), {1} < frozenset([1, 2]))
big = frozenset([1, 10 ** 30])
print(10 ** 30 in big, 1 in big, len(big & {1}), hash(big) == hash(frozenset([10 ** 30, 1])))
