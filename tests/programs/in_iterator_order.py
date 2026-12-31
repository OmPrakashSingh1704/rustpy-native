def item(n):
    print("item", n)
    return n


def numbers(stop):
    print("iterator")
    for n in range(stop):
        print("gives", n)
        yield n


print(item(2) in numbers(5))
print(item(9) not in numbers(3))

rest = iter([1, 2, 3, 4, 5])
print(3 in rest, list(rest))
print(1 in iter([]), 0 not in iter([]))


class Loose:
    def __init__(self, n):
        self.n = n

    def __eq__(self, other):
        print("eq", self.n, other.n)
        return self.n % 10 == other.n % 10


print(Loose(13) in iter([Loose(1), Loose(3), Loose(5)]))


class Broken:
    def __eq__(self, other):
        raise ValueError("no")


try:
    print(Broken() in iter([Broken()]))
except ValueError as e:
    print("caught", e)

print(2 in iter([1, 2]) and 5 in iter([4, 5]), 7 in iter([7]) or 8 in iter([]))


def inside(values):
    return [x for x in range(6) if x in iter(values)]


print(inside([1, 4, 9]))
check = lambda n: n in (x * x for x in range(5))
print(check(9), check(10))


def gen():
    for n in range(4):
        yield n in iter([0, 2])


print(list(gen()))


class Box:
    def __init__(self, values):
        self.values = values

    def has(self, n):
        return n in iter(self.values)


print(Box(["a", "b"]).has("b"), Box(["a"]).has("c"))
words = iter("hello world".split())
print("world" in words, "hello" in words)
total = 0
for r in range(10):
    if r in (n for n in range(0, 10, 3)):
        total += r
print(total)
