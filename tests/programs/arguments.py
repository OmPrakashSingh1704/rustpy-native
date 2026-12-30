"""Default values, arguments with names, *args and **kwargs."""

def greet(name, greeting="Hello", mark="!", times=1):
    return (greeting + ", " + name + mark) * times

print(greet("Ann"), greet("Bob", "Hi"), greet("Cy", mark="?"), greet(times=2, name="Di", mark="."))

def show(label, value):
    print(label, value)
    return value

def three(a, b, c):
    return a * 100 + b * 10 + c

# Arguments are evaluated in the order they are written.
print(three(c=show("c", 1), a=show("a", 2), b=show("b", 3)))
base = 10

def scaled(x, factor=base * 2, offset=-1, ratio=(1, 2.5)):
    return x * factor + offset + ratio[1]

base = 99
print(scaled(1), scaled(1, 1), scaled(1, ratio=(0, 0.5)), scaled(offset=0, x=2))

def remember(item, seen=[0]):
    seen.append(item)
    return seen

print(remember(1), remember(2), remember(3, [7]), remember(4))

def collect(item, into: list[str] = []):
    into.append(item)
    return len(into)

print(collect("a"), collect("b"), collect("c", []))

def fresh(item, into=None):
    if into is None:
        into = []
    into.append(item)
    return into

print(fresh(1), fresh(2), fresh(3, [0]), fresh("x"), fresh("y", into=["w"]))

def either(xs=None, n=None, sep=None):
    xs = xs or [1, 2]
    if n is None or n < 0:
        n = len(xs)
    sep = "-" if sep is None else sep
    return sep.join([str(x) for x in xs[:n]])

print(either(), either([5, 6, 7], 2), either(n=1), either([1, 2], -1, sep="+"), either([9]))

def count(x):
    if x is None:
        return 0
    elif isinstance(x, str):
        return len(x)
    return x + 1

print(count(None), count("four"), count(5))

def total(*numbers, start=0):
    result = start
    for n in numbers:
        result += n
    return result

print(total(), total(1), total(1, 2, 3), total(1, 2, start=10), total(1.5, 2.5, start=0.5))

def describe(first, *rest, sep=", ", **options):
    text = first + sep + str(len(rest)) + " " + str(rest)
    for key, value in options.items():
        text += f" {key}={value}"
    if not rest:
        text += " (no rest)"
    return text

print(describe("a"), "|", describe("a", 1, "x", sep=";"), "|", describe("b", width=3, height=4))
print(describe("c", [1], (2, 3), color="red" + str(1), size="big"), len(describe("d", x=True)))

def forward(*args):
    return total(*args) + three(*(1, 2, 3)) + total(0, *args, 5)

def pair():
    print("pair", end=" ")
    return (4, 5)

point = (7, 8)
print(forward(1, 2), three(*point, 9), three(*pair(), 6), three(1, *pair()), total(*point, *pair(), start=1))

def only(a, /, b, *, c, d=4):
    return a * 1000 + b * 100 + c * 10 + d

print(only(1, 2, c=3), only(1, b=2, d=5, c=0))

def first_of(*items):
    return items[0] if len(items) > 0 else "none"

def biggest(*items):
    if len(items) == 0:
        return -1
    return max(items)

print(first_of("x", 2), first_of(), biggest(3, 9, 4), biggest(), sum((1, 2)))
words = ["to", "be", "or"]
print(*words)
print(*words, sep="-", end="!\n")
print("n:", *[1.5, 2.0], True, *(1, "z"), None, sep=", ")
print(*point, "end")
print(*"abc", *{"k": 1})
print(*[], end="empty\n")

class Shape:
    def __init__(self, name="shape", *tags, scale=1.0, parent=None):
        self.name = name
        self.tags = [str(t) for t in tags]
        self.scale = scale
        self.parent = parent

    def area(self, unit="cm", rounded=False):
        return "?" + unit

    def summary(self, prefix="> ", *, unit="m"):
        return prefix + self.name + " " + self.area(unit) + " " + str(self.scale) + " " + "/".join(self.tags)

class Square(Shape):
    def __init__(self, side=2, **options):
        super().__init__("square", "flat", "even", scale=side * 0.5)
        self.side = side
        self.options = options

    def area(self, unit="mm", rounded=True, extra=[1]):
        extra.append(len(extra))
        return str(self.side * self.side) + unit + str(rounded) + str(len(extra))

shapes = [Shape(), Square(), Square(3), Square(side=4, color=1, depth=2), Shape("x", "1", "t", scale=3.0)]
for s in shapes:
    print(s.summary(), s.area(), s.summary(prefix="* ", unit="in"), s.area(rounded=False), s.area("km"))
child = Shape(parent=shapes[1], name="child")
print(child.parent.name, shapes[0].parent is None, Shape.area(child, unit="ly"))

class Node:
    def __init__(self, value, next=None):
        self.value = value
        self.next = next

def length(node=None, so_far=0):
    if node is None:
        return so_far
    return length(node.next, so_far + 1)

print(length(Node(1, Node(2, next=Node(3)))), length(), length(None, 7), length(so_far=2))

def ensure(node=None):
    if node is None:
        node = Node(42)
    return node.value

print(ensure(), ensure(Node(1)))

def recurse(n, acc=None, *, depth=0):
    acc = acc if acc is not None else [n]
    if n == 0:
        return acc
    acc.append(depth)
    return recurse(n - 1, acc=acc, depth=depth + 1)

print(recurse(3), recurse(2, [9]))

def doubled(*items):
    for i, item in enumerate(items):
        print(i, item, end="; ")
    return [item * 2 for item in items]

print(doubled("a", "b"), doubled(), doubled(*(), 1))
