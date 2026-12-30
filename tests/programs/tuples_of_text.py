# Tuples whose length is known at run time, together with strings.
import cmath

parts = tuple("abc")
print("abcdef".startswith(parts), "xyz".startswith(tuple(["a", "x"])), "b.py".endswith(tuple([".txt", ".py"])))
print("abc".startswith(tuple(["b"]), 1), "abc".endswith(parts[:2]), b"ab".startswith(tuple([b"x", b"a"])))
a, *rest = "hello"
print(a, rest, tuple(rest), frozenset(rest) == frozenset("ello"))
print(sum([(1, 2), (3,)], ()), sum([tuple(range(3))], (9,)))
print(sum(tuple([1.5, 2.5]), 1), sum(frozenset([1, 2, 3]), 2 ** 70))
print([x in range(3) for x in tuple([1, 5, 2])])
print("{} {:>5} {name}".format(tuple([1, 2]), "x", name=frozenset([1])))
print("{:.3f}".format(10 ** -2), "%s %s" % tuple(["a", "b"]))
print({frozenset("ab"): "x"}[frozenset("ba")], "abc".translate(str.maketrans({"a": "1", "b": None})))
k = 2
print(tuple([3, 4])[-k:], (1, "a", 2.5)[k - 1], cmath.sqrt(-4), tuple([2]) * k)
