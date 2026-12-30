# Generator expressions, and iterators and views as values.
squares = (x * x for x in range(5))
print(next(squares), next(squares), list(squares), list(squares))
print(sum(x for x in range(101)), sum(x * 0.1 for x in range(11)), sum(x > 2 for x in range(5)))
print(max(len(w) for w in ["a", "bcd", "ef"]), min(-x for x in [3, 1]), sorted(-x for x in [1, 3, 2]))
print(", ".join(str(x) for x in [1, 2, 3]), dict((k, k * 2) for k in range(3)))


def noisy(x):
    print("see", x)
    return x > 1


print(any(noisy(x) for x in [0, 1, 2, 3]), all(noisy(x) for x in [5, 0, 7]))
print(any(noisy(x) for x in [0][1:]), all(x for x in ["a", ""]), any(c == "b" for c in "abc"))
print(any(noisy(x + y) for x in range(2) for y in range(3)))
print(any(map(noisy, [2, 3])), all(filter(None, [1, 0, 2])), sum(map(abs, [-1, -2])))
print([x for x in (y + 1 for y in (z * 2 for z in range(3)))])

pairs = enumerate(["a", "b", "c"], start=1)
print(next(pairs), type(pairs).__name__)
for i, name in pairs:
    print(i, name)
print(next(pairs, (0, "none")))

both = zip([1, 2, 3], "xyz")
print(next(both), list(both))
keep = [enumerate("ab"), enumerate("cd", 5)]
print([list(e) for e in keep])

mapped = map(lambda x: x + 0.5, [1, 2])
print(next(mapped), next(mapped), next(mapped, 0.0))
odd = filter(lambda x: x % 2, range(10))
print(next(odd), list(odd))
back = reversed([1, 2, 3])
print(next(back), list(back))

items = [1, 2]
it = iter(items)
print(next(it))
items.append(3)
print(list(it))
print(next(iter("hello")), next(iter({"k": 1})), next(iter((1, 2))), next(iter(range(4, 9))))

ages = {"ann": 30, "bob": 25}
view = ages.items()
keys = ages.keys()
values = ages.values()
print(view, keys, values, len(view))
ages["cy"] = 41
print(list(view), list(keys), sorted(values), sum(values), len(keys))
for name, age in view:
    print(name, age, end=" ")
print()
print("bob" in keys, "dan" in keys, 41 in values, ("ann", 30) in view, ("ann", 31) in view)
print([k for k in keys], max(view, key=lambda pair: pair[1]), bool(view))
print(type(view).__name__, sorted(ages.items(), key=lambda kv: kv[1]))


def pairs_of(d):
    return d.items()


def total(iterable):
    result = 0
    for x in iterable:
        result += x
    return result


print(dict(pairs_of(ages)), total(ages.values()), total(iter([1, 2])), total(x for x in (4, 5)))

# Only the first iterable is evaluated at once.
data = [1, 2, 3]
lazy = (x * factor for x in data)
factor = 10
data = [7]
print(list(lazy))


def scoped(n):
    rows = ((i, j) for i in range(n) for j in range(i) if (i + j) % 2)
    return list(rows)


print(scoped(4))
grid = ((x * y for y in range(1, 4)) for x in range(1, 4))
print([list(row) for row in grid])


def grouped(words):
    it = iter(words)
    while True:
        first = next(it, "")
        if first == "":
            return
        yield first, next(it, "-")


print(list(grouped(["a", "b", "c"])))
seq = iter([1, 2, 3, 4])
print(list(zip(seq, seq)))
long = iter(["a" + str(i) for i in range(5)])
print(list(zip(long, [1, 2])), next(long), list(long))
more = []
more.extend(x * 2 for x in range(3))
more += (x for x in [9])
print(more)
words = {"x": ["a" + "b"]}
for name, group in words.items():
    group.append(name)
print(words)
print(*(x + 1 for x in range(3)), sep="-")
print(it is iter(it))
chars = (c for c in "a\u00e9b" if c != "b")
print(list(chars))
print(sum(1 for _ in range(1000) if _ % 7 == 0))
