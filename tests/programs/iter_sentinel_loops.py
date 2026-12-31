# iter(function, sentinel) in loops: the order of ==, StopIteration, else,
# break and continue are those of CPython
class Probe:
    def __init__(self, name, n):
        self.name = name
        self.n = n

    def __eq__(self, other):
        print("eq called on", self.name)
        return self.n == other.n


class Box:
    def __init__(self):
        self.n = 3

    def next(self):
        self.n -= 1
        return Probe("value", self.n)


for p in iter(Box().next, Probe("sentinel", 0)):
    print("got", p.n)
print([p.n for p in iter(Box().next, Probe("sentinel", 0))])
print([p.n for p in list(iter(Box().next, Probe("sentinel", 0)))])

calls = [0]


def ends():
    calls[0] += 1
    if calls[0] > 2:
        raise StopIteration
    return calls[0]


for v in iter(ends, 0):
    print("value", v)
else:
    print("else after StopIteration")
calls[0] = 0
print(list(iter(ends, 0)))

count = [0]


def up():
    count[0] += 1
    return count[0]


for v in iter(up, 5):
    if v == 2:
        continue
    print("loop", v)
else:
    print("else after sentinel")
count[0] = 0
for v in iter(up, 5):
    if v == 3:
        print("break at", v)
        break
else:
    print("not printed")
count[0] = 0
pairs = [(1, "a"), (2, "b"), (0, "")]
for n, s in iter(lambda: pairs.pop(0), (0, "")):
    print(n, s)
count[0] = 0
print(sum(v for v in iter(up, 4)), [a * b for a in iter(up, 7) for b in (1, 2)])
f = up
count[0] = 0
for v in iter(f, 3):
    f = None
    print("same function", v)
