# iter(function, sentinel) calls the function until it returns the sentinel
vals = [3, 2, 1, 0, 5]


def take():
    return vals.pop(0)


print(list(iter(take, 0)), vals)


class Counter:
    def __init__(self):
        self.n = 0

    def step(self):
        self.n += 1
        return self.n


c = Counter()
for n in iter(c.step, 4):
    print("got", n)
it = iter(c.step, 6)
print(next(it), next(it, "end"), next(it, "end"))


class Reader:
    def __init__(self, lines):
        self.lines = lines

    def readline(self):
        return self.lines.pop(0) if self.lines else ""


f = Reader(["one\n", "two\n", "\n", "three\n"])
print(list(iter(f.readline, "")))
words = iter(lambda: "x", "x")
print(list(words), sum(iter([0, 4, 5].pop, 0)))
lines = ["b", "a", "STOP", "c"]
print(sorted(iter(lambda: lines.pop(0), "STOP")), lines)
