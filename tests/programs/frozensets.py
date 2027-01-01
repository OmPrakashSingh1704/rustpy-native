# frozenset

f = frozenset([3, 1, 2, 1])
print(f, len(f), 1 in f, 9 in f, frozenset(), frozenset("a"), bool(frozenset()))
print(f | {7}, f & {1, 9}, f - {1}, f ^ {1, 8}, {7} | f, type({7} | f).__name__, type(f | {7}).__name__)
print(f == {1, 2, 3}, {1, 2, 3} == f, f <= {1, 2, 3, 4}, f < f, f.issubset([1, 2, 3]), f.isdisjoint([5]))
print(hash(frozenset([1, 2, 3])), hash(frozenset()), hash(frozenset(range(100))), hash(frozenset([(1, 2), (3, 4)])))
s = {frozenset([1, 2]), frozenset([2, 1]), frozenset()}
print(len(s), frozenset([1, 2]) in s, frozenset([5]) in s)
d = {frozenset("ab"): 1}
d[frozenset("ba")] = 2
print(len(d), d[frozenset(["a", "b"])])
print(f.union([4], (5,), {6}), f.intersection([1, 2], [2]), f.difference([1], [2]), f.copy() == f, sorted(f))
for x in f:
    print(x, end=" ")
print(isinstance(f, frozenset), isinstance(f, set), repr(f), f"{f}")
g = frozenset()
for i in range(3):
    g = g | {i}
    g |= frozenset([i * 10])
print(sorted(g), min(f), sum(f), max(g), list(frozenset([1])), tuple(frozenset([1])), set(f), frozenset({1, 2}), frozenset(f) == f)
m = [1, frozenset([2]), {2}]
for x in m:
    if isinstance(x, frozenset):
        print("frozen", x)
    elif isinstance(x, set):
        print("set", x)
        x.add(3)
    else:
        print(x)
print(m, m[1] == {2}, m[1] in m)
print({frozenset([i, i + 1]) for i in range(3)} == {frozenset((1, 0)), frozenset((2, 1)), frozenset((2, 3))})
print(frozenset(range(3)), frozenset(x % 3 for x in range(10)), {f, frozenset([9])} == {f})
class A:
    pass
a = A()
q = frozenset([a])
print(a in q, len(q), next(iter(q)) is a)
# A set is looked for in others as if it was a frozenset.
s = {1, 2}
sets = {frozenset([2, 1]), frozenset(["a"]), frozenset()}
print(s in sets, s not in sets, {1} in sets, {"a"} in sets, set() in sets, s | {3} in sets, s in frozenset(sets))
ints = {frozenset([1]), frozenset([3, 2])}
mixed = {3, 2}
print(mixed in ints, {2, "a"} in ints, {1} in {1, 2}, {1} in {1, frozenset([1])}, {1} in set())
mixed.add("a")
print(len(mixed), mixed in ints)
options = {"a": {1}, "b": {2}}
print([options.get(key) in ints for key in "abc"], options.get("c") in {None, frozenset([1])})
for x in [1, {1}, frozenset([1])]:
    if isinstance(x, set):
        print(x in ints, x)
def found(s, sets):
    return s in sets
print(found({1}, ints), found({"a"}, sets), found({1}, {1}))
ints.discard({5})
ints.discard({1})
sets.remove(s)
s.add(3)
print(ints, len(sets), s)
def missing(sets, key):
    try:
        sets.remove(key)
    except KeyError as e:
        return type(e.args[0]).__name__, str(e)
print(missing(sets, {1}), missing({4}, {1}), missing({1}, {1} & {2}))
