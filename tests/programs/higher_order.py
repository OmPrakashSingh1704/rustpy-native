# Functions, methods and classes as values.
def double(x):
    return x * 2


def triple(x):
    return x * 3


def apply(f, value):
    return f(value)


def compose(*functions):
    def run(value):
        for f in functions:
            value = f(value)
        return value
    return run


print(apply(double, 4), apply(double, "ab"), apply(triple, 1.5), apply(len, "four"), apply(str, 12) + "!")
f = double
print(f(1))
f = triple
print(f(1))
print(compose(double, triple, double)(1))

table = {"double": double, "triple": triple, "neg": lambda x: -x}
for name in table:
    print(name, table[name](5))
operations = [("add", lambda a, b: a + b), ("mul", lambda a, b: a * b)]
for name, operation in operations:
    print(name, operation(3, 4))


class Point:
    def __init__(self, x, y):
        self.x = x
        self.y = y

    def total(self):
        return self.x + self.y

    def moved(self, dx, dy=0):
        return Point(self.x + dx, self.y + dy)

    def __repr__(self):
        return f"Point({self.x}, {self.y})"


class Button:
    def __init__(self, label, on_click=None):
        self.label = label
        self.on_click = on_click

    def click(self):
        if self.on_click is not None:
            self.on_click(self.label)
        else:
            print(self.label, "does nothing")


log = []
Button("ok", log.append).click()
Button("cancel", lambda text: print("clicked", text)).click()
Button("idle").click()
print(log)

p = Point(1, 2)
method = p.total
p.x = 10
print(method(), Point.total(p), apply(Point.total, p))
move = p.moved
print(move(1), move(1, 2), move(dy=5, dx=0))
make = Point
print(make(3, 4), [make(i, i) for i in range(2)])

words = ["pear", "Fig", "apple", "kiwi", "Date"]
print(sorted(words, key=len), sorted(words, key=str.lower), sorted(words, key=len, reverse=True))
words.sort(key=lambda w: (len(w), w))
print(words)
print(min(words, key=len), max(words, key=len), max(3, -7, 5, key=abs), sorted([3, 1, 2], key=None))
points = [Point(3, 1), Point(1, 5), Point(2, 2)]
print(sorted(points, key=lambda q: q.x), min(points, key=Point.total), max(points, key=lambda q: q.y))
counts = {"a": 3, "b": 7, "c": 5}
print(max(counts, key=counts.get), sorted(counts, key=counts.get), sorted(counts.items(), key=lambda kv: -kv[1]))

print(list(map(double, [1, 2, 3])), list(map(str, [1, 2])), list(map(lambda a, b: a + b, [1, 2], [10, 20, 30])))
print(list(filter(lambda n: n % 2 == 0, range(10))), list(filter(None, [0, 1, 2, 0])), ", ".join(map(str, [1, 2])))
for i, text in enumerate(map(str.upper, ["x", "y"])):
    print(i, text)
print(sum(map(int, "1 2 3".split())), list(map(round, [1.6, 2.2])), max(map(len, words)))
print([a * b for a, b in zip(map(int, ["1", "2"]), filter(lambda v: v > 1, [1, 2, 3]))])


def find(items, test):
    for item in items:
        if test(item):
            return item
    return None


found = find(points, lambda q: q.x == 2)
print(found, find(points, lambda q: q.x == 99))


def choose(kind):
    if kind == "up":
        return str.upper
    if kind == "len":
        return None
    return str.title


chosen = choose("up")
if chosen:
    print(chosen("hey"))
print(choose("len") is None, choose("x")("  hey you "))
print(double.__name__, choose("up").__name__, f == triple, f is double, f != double)
print(len, str, Point, make == Point)


def accumulate(f, items, start):
    result = start
    for item in items:
        result = f(result, item)
    return result


print(accumulate(lambda a, b: a + b, [1, 2, 3], 0), accumulate(max, [4, 9, 2], 0))
print(accumulate(lambda text, n: text + str(n), [1, 2, 3], ""))
