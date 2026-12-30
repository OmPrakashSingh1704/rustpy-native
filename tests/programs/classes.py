"""Classes: attributes, methods, class variables and ownership."""

class Counter:
    """Counts things."""

    def __init__(self, start):
        self.value = start
        self.log = []

    def add(self, n):
        self.value += n
        self.log.append(n)
        return self

    def total(self):
        return self.value * 1

c = Counter(5)
c.add(3).add(4)
print(c.value, c.log, c.total(), len(c.log))
c.value = 100
c.log[0] = 9
c.log += [1]
c.value //= 7
d = c
d.value += 1
print(c.value, c.log, c is d, c is not d, c == d, c != Counter(1), Counter(1) == Counter(1))

class Empty:
    pass

class Point:
    dimensions = 2
    made = 0
    names = []

    def __init__(self, x, y):
        self.x, self.y = x, y
        Point.made += 1
        self.names.append(f"p{x}")

    def moved(self, dx, dy):
        return Point(self.x + dx, self.y + dy)

    def swap(self):
        self.x, self.y = self.y, self.x

p = Point(1, 2)
q = p.moved(10, 20)
q.swap()
print(p.x, p.y, q.x, q.y, Point.made, p.dimensions, Point.dimensions, Point.names, isinstance(p, Point), isinstance(Empty(), Point))
p.x, q.y = q.x, p.x
print(p.x, q.y)

class Text:
    def __init__(self, text):
        self.text = text + "!"
        self.parts = {}
        self.pair = (text, 1)

    def grow(self, more):
        self.text += more
        self.text += self.text[0]
        for ch in more:
            self.text += ch
        self.parts[more] = self.parts.get(more, 0) + 1
        self.pair = (self.pair[0] + more, self.pair[1] + 1)
        return self.text

t = Text("ab")
old = t.text
print(t.grow("xy" + str(1)), t.grow("z"), old, t.parts, t.pair)
t.text = t.text * 2
print(t.text, [t.text, t.text][1], f"{t.text:.3}|{t.pair[1]:>3}")

class Defaults:
    level = 1
    label = "none"

    def raise_level(self):
        self.level += 1
        return self.level

    def rename(self, label):
        if label != "":
            self.label = label

a, b = Defaults(), Defaults()
print(a.raise_level(), a.raise_level(), b.level, Defaults.level)
Defaults.level = 10
a.rename("a" + str(1))
b.rename("")
print(a.level, b.level, b.raise_level(), a.label, b.label, Defaults.label)

class Maybe:
    def __init__(self, n):
        if n > 0:
            self.n = n
            self.sign = "+"
        else:
            self.n = -n
            self.sign = "-" + str(n)
        if n > 100:
            self.big = [n]
        self.setup()

    def setup(self):
        self.late = self.n * 2

for n in [5, -3, 200]:
    m = Maybe(n)
    print(m.n, m.sign, m.late, end=" ")
    if n > 100:
        m.big.append(1)
        print(m.big)

class Stack:
    def __init__(self):
        self.items = []

    def push(self, item):
        self.items.append(item)

    def pop(self):
        return self.items.pop()

    def is_empty(self):
        return not self.items

s = Stack()
for word in "to be or not".split():
    s.push(word)
while not s.is_empty():
    print(s.pop(), end=" ")
print()
points = [Point(3, 1), Point(1, 2), Point(2, 3)]
points.append(p)
print([o.x for o in points], sum([o.y for o in points]), points.index(p), p in points, Point(3, 1) in points, points.count(points[0]))
for i, o in enumerate(points):
    o.x = i * 10
print([o.x for o in points], p.x, max([(o.y, o.x) for o in points]))
by_name = {"first": points[0], "last": points[-1]}
by_name["first"].x = 77
print(points[0].x, by_name["last"] is p, by_name["last"].y, sorted(by_name))
owners = {p: "p", q: "q"}
print(owners[p], owners[q], points[1] in owners, len(owners))
holder = ("name", points[1])
holder[1].y = 55
print(points[1].y, holder[1] is points[1])
current = Counter(1)

def replace():
    global current
    current = Counter(50)
    return 1

print(current.value, replace(), current.value, current.add(replace()).value, current.value)
current.log.append(replace())
current.value += replace()
print(current.value, current.log)
Counter.add(current, 5)
print(current.total())

b.label = "outside"
print(a.label, b.label, Defaults().label, Defaults.label)

class Special(Defaults):
    def boost(self):
        self.level = 99

def level_of(d):
    return d.level

special = Special()
special.boost()
print(level_of(special), level_of(Special()), level_of(b))
