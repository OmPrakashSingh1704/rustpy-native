# Generator functions: state, send, close, return values and delegation.


def count(start, stop, step=1):
    while start < stop:
        yield start
        start += step


print(list(count(0, 10, 3)))
for a, b in zip(count(0, 5), count(10, 13)):
    print(a, b, end="; ")
print()


def fibonacci():
    a, b = 0, 1
    while True:
        yield a
        a, b = b, a + b


def take(n, items):
    for item in items:
        if n == 0:
            return
        n -= 1
        yield item


print(list(take(12, fibonacci())))
print(sum(take(50, fibonacci())))


def chunks(text, size):
    part = ""
    for c in text:
        part += c
        if len(part) == size:
            yield part
            part = ""
    if part:
        yield part


print(list(chunks("abcdefgh", 3)), "|".join(chunks("hello world", 4)))


# The values of a half-evaluated expression survive a yield.
def halves(x):
    text = "n" + str(x)
    result = [text + "a", text + (yield x) + "b", str((yield x + 1) + "c")]
    yield len(result)
    print(result)


h = halves(5)
print(next(h), h.send("first"), h.send("second"))
print(next(h, -1))


def average():
    total = 0.0
    n = 0
    mean = 0.0
    while True:
        total += yield mean
        n += 1
        mean = total / n


avg = average()
next(avg)
print(avg.send(10.0), avg.send(20.0), avg.send(60.0))
avg.close()
print(next(avg, -1.0))


# What nobody uses can still be sent.
def ignores():
    yield 1
    yield 2


g = ignores()
print(next(g), g.send(None))


def flatten(items):
    for item in items:
        yield from item
        yield -1


print(list(flatten([[1, 2], [], [3]])))
print(list(flatten([(1, 2), (3, 4)])))


class Node:
    def __init__(self, value, left=None, right=None):
        self.value = value
        self.left = left
        self.right = right

    def walk(self):
        if self.left is not None:
            yield from self.left.walk()
        yield self.value
        if self.right is not None:
            yield from self.right.walk()


tree = Node(4, Node(2, Node(1), Node(3)), Node(6, Node(5)))
print(list(tree.walk()), max(tree.walk()), sum(tree.walk()))


def inner():
    received = []
    for i in range(3):
        received.append((yield i))
    return received


def outer():
    result = yield from inner()
    print("inner returned", result)
    yield len(result)


o = outer()
print(next(o))
print(o.send("x"), o.send("y"), o.send("z"))
print(list(o))


# Everything is released when a generator is dropped halfway.
def names():
    first = "a" * 3
    second = [first, first + "b"]
    for name in second:
        for other in second:
            yield name + other, second


n = names()
print(next(n))
print(next(n))
n = names()
print(next(n)[0])
del n


# Generators in containers and attributes, and shared ones.
gens = [count(i, i + 3) for i in range(3)]
print([next(g) for g in gens], [next(g) for g in gens])
print([list(g) for g in gens])


class Source:
    def __init__(self, items):
        self.items = items
        self.stream = self.produce()

    def produce(self):
        for item in self.items:
            yield item * 2

    def pull(self):
        return next(self.stream, 0)


source = Source([1, 2])
print(source.pull(), source.pull(), source.pull())

by_name = {"evens": count(0, 6, 2), "odds": count(1, 6, 2)}
print({name: list(g) for name, g in by_name.items()})

shared = count(0, 6)
for i in shared:
    print(i, next(shared), end=" ")
print()


# Closures and loop variables.
def counters():
    total = 0

    def add(n):
        nonlocal total
        total += n
        return total

    for i in range(4):
        yield add
    print("total", total)


for add in counters():
    print(add(5), end=" ")


def makers():
    for i in range(3):
        yield lambda x: x + i


print([f(10) for f in makers()])


def nested(n):
    def squares():
        for i in range(n):
            yield i * i

    yield from squares()
    yield from squares()


print(list(nested(3)))


def pipeline(lines):
    stripped = (line.strip() for line in lines)
    words = (word for line in stripped if line for word in line.split())
    return (word.upper() for word in words if len(word) > 1)


print(list(pipeline([" ab c ", "", "de fg"])))


def early(flag):
    if flag:
        return
    yield "never"


print(list(early(True)), list(early(False)))


def permutations(items):
    if len(items) <= 1:
        yield items[:]
    else:
        for i in range(len(items)):
            for rest in permutations(items[:i] + items[i + 1:]):
                yield [items[i]] + rest


print(len(list(permutations([1, 2, 3, 4]))), list(permutations(["a", "b", "c"])))




def flags():
    yield True
    yield False


print(any(flags()), all(flags()), list(flags()))
print(type(count(0, 1)).__name__)
first, second = next(count(1, 2)), next(count(7, 9))
print(first, second)
it = iter(count(0, 3))
print(next(it), [x for x in it])


def primes(limit):
    sieve = [True] * limit
    for n in range(2, limit):
        if sieve[n]:
            yield n
            for m in range(n * n, limit, n):
                sieve[m] = False


print(sum(primes(1000)), [p for p in primes(30) if p % 4 == 1])
