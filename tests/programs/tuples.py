"""Tuples, unpacking, enumerate and zip."""
t = (1, "two" + str(2), 3.5, None, True)
print(t, t[0], t[1], t[-1], t[2] * 2, len(t), bool(t), (), (1,), not (), str(t) + "!")
a, b = 1, 2
a, b = b, a
print(a, b)
a, b = b, a + b
print(a, b)
x, (y, z), w = "x", ("y" + str(1), [1, 2]), {"k": (1, 2)}
print(x, y, z, w, w["k"][1])
s, u = "left" + str(1), "right" + str(2)
s, u = u, s
s, u = u + s, s + u
print(s, u)
xs = [1, 2, 3]
xs[0], xs[2] = xs[2], xs[0]
print(xs)
i = 0
i, xs[i] = 2, 99
print(i, xs)
first, second, third = xs
print(first, second, third)
(p, q) = [str(n) + "s" for n in range(2)]
print(p, q)
one, = [5]
print(one)

def divide(n, d):
    return n // d, n % d

quotient, rest = divide(17, 5)
print(quotient, rest, divide(9, 4), divide(9, 4)[1])

def swap(pair):
    left, right = pair
    return right, left

print(swap((1, "a" + str(1))), swap(swap(("b", 2.5))), swap(([1], [2])))

def minmax(values):
    low, high = values[0], values[0]
    for value in values:
        low, high = min(low, value), max(high, value)
    return low, high

print(minmax([3, 1, 2]), minmax(["b", "c", "a"]), minmax([(2, "x"), (1, "y")]))

print((1, 2) == (1, 2), (1, "a") != (1, "b"), (1, 2) < (1, 3), (2, "a") <= (1, "b"), (1.5, [1, 2]) > (1.5, [1, 1]))
print([1, 2] < [1, 2, 3], [2] > [1, 9], ["a", "b"] >= ["a", "c"], [[1], [2]] < [[1], [3]], max([1, 2], [1, 3]), () == ())
points = [(3, "c"), (1, "b"), (1, "a"), (2, "z")]
points.sort()
print(points, sorted(points, reverse=True), max(points), min(points), (1, "a") in points, points.index((2, "z")))
points.append((0, "n" + str(1)))
points += [(9, "m")]
print(points, points[-2][1], sum([n for n, name in points]), [name for n, name in points if n])
nested = ((1, 2), ("a", ("b", [1.5])))
print(nested, nested[0][1], nested[1][1][1][0], nested[1][0] + nested[1][1][0])
same = (4, 5, 6)
total = 0
for n in same:
    total += n
for n in range(-3, 3):
    total += same[n]
print(total, 5 in same, 7 in same, 3 not in (1, 2), "b" in ("a", "b"), list(same), sorted((3, 1, 2)), sum(same), max(same), min((2.5, 1.5)))
for word in ("to", "be"):
    for c in word, word:
        print(c, end=" ")
print(", ".join(("x", "y")))

# enumerate and zip
names = ["ann", "bob", "cy"]
ages = [31, 25, 40, 99]
for i, name in enumerate(names):
    print(i, name, end="; ")
for i, name in enumerate(names, 1):
    print(i, name, end="; ")
for i, c in enumerate("hé!", start=-1):
    print(i, c, end="; ")
print()
for name, age in zip(names, ages):
    print(name, age, end="; ")
for i, (name, age) in enumerate(zip(names, ages)):
    if i == 1:
        continue
    print(i, name, age, end="; ")
else:
    print("done")
for a1, b1, c1, d1 in zip(range(3), "xyz", {"k": 1, "l": 2, "m": 3}, (True, False, True)):
    print(a1, b1, c1, d1, end="; ")
print()
for pair in enumerate(names):
    print(pair, pair[1], end=" ")
for item in {"a": 1, "b": 2}.items():
    print(item, end=" ")
for (i, j), k in zip([(1, 2), (3, 4)], ["p", "q"]):
    print(i + j, k, end=" ")
print()
print(list(enumerate("ab")), list(zip([1, 2], "ab")), list({"z": 1}.items()), sorted({"b": 1, "a": 2}.items()), sorted(zip([2, 1], "ab")))
print([i * v for i, v in enumerate([5, 6, 7])], {k: v for k, v in zip("abc", range(3))}, dict(zip(names, ages)), dict([("a", 1), ("b", 2)]), max(zip([1, 2], [3, 4])))
print([(i, j) for i in range(2) for j in "ab"], [pair for pair in zip([1], [2])], len(list(zip(names, ages[:0]))))
matrix = [[1, 2, 3], [4, 5, 6]]
print([a * b for a, b in zip(matrix[0], matrix[1])], [[row[i] for row in matrix] for i in range(3)])

# Tuples as dict keys and values
grid = {(0, 0): "start", (1, 2): "end" + str(1)}
grid[(0, 1)] = "mid"
grid[1, 1] = "auto"
print(grid, grid[(1, 2)], grid[1, 1], (5, 5) in grid, grid.get((5, 5), "none"))
for (row, col), label in grid.items():
    print(row + col, label, end=" ")
print()
counts = {}
for word in "a b a c b a".split():
    counts[word] = counts.get(word, 0) + 1
ranked = sorted([(-n, word) for word, n in counts.items()])
print(ranked, [(word, -n) for n, word in ranked])
stats = {"x": (1, [2.5])}
stats["y"] = (2, [])
stats["y"][1].append(1.5)
print(stats, {(1.0, "k"): 0}[(1.0, "k")], {(0.0, 1): "zero"}[(-0.0, 1)])
seen = {(i % 3, str(i % 2)): i for i in range(20)}
print(seen, len(seen))
later = []
later.append(("n", []))
later[0][1].append(3)
print(later)
declared: list[tuple[int, str]] = []
print(declared, len(declared))

# Changes while a tuple or loop is in use
data = ("keep" + str(1), 1)

def replace():
    global data, names
    data = ("new" + str(2), 2)
    names = ["other" + str(3)]
    return "r"

print(data[0], replace(), data[0])
data = ("again" + str(1), 5)
print(data[0] + replace() + data[0])
for i, name in enumerate(names):
    names = ["gone"]
    if i < 3:
        names.append(name + "!")
print(names)
queue = [("job" + str(1), 0)]
while queue:
    job, depth = queue.pop()
    print(job, depth, end=" ")
    if depth < 3:
        queue.append((job + "." + str(depth), depth + 1))
print()

def find(items, wanted):
    for i, (key, value) in enumerate(items):
        if key == wanted:
            return i, value
    return -1, "none"

print(find([("a", "1"), ("b" + str(1), "2" + str(2))], "b1"), find([("a", "x")], "q"))

def fib(n):
    a, b = 0, 1
    for _ in range(n):
        a, b = b, a + b
    return a

print(fib(90))
