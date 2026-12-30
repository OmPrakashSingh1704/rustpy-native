"""Unpacking lists and dicts in calls."""

def three(a, b, c=30):
    return a * 100 + b * 10 + c

xs = [1, 2]
print(three(*xs), three(*[4, 5, 6]), three(*xs + [3]), three(7, *xs), three(*xs, c=9), three(1, 2, *[0][:0]))
row = "8,9".split(",")

def join(first, second="?", *, sep="-"):
    return first + sep + second

print(join(*row), join(*row, sep="+"), join(*["a", "b"][:1]), join(*[str(x) for x in xs]))

def numbers():
    print("numbers", end=" ")
    return [3, 4]

print(three(*numbers()), xs)

def popped(a, b=0, last=0):
    return (a, b, last)

print(popped(*xs, last=xs.pop()), xs)
xs.append(2)
print(popped(5, *xs[1:], last=7), popped(0, *xs[:1], last=xs.pop()), xs)
xs.append(2)
size = {"b": 2, "a": 1}
print(three(**size), three(5, **{"b": 6}), three(**{"c": 0, "b": 1, "a": 2}), three(c=4, **size), size)
print(join("x", **{"sep": ":", "second": "y"}), join("x", **dict([("second", "z")])))

def options(name, **rest):
    return name + str(rest) + str(len(rest))

print(options("n", **size), options("m", z=9, **size), options(**{"name": "k", "other": "v"}))

def outer(*args, **kwargs):
    print(len(args), kwargs, end=" ")
    return inner(*args, **kwargs)

def inner(a, b=2, *, c=3):
    return [a, b, c]

print(outer(1), outer(1, 5), outer(1, c=7), outer(b=8, a=9), outer(4, b=5, c=6))

class Widget:
    def __init__(self, name="widget", width=1, height=1, parent=None):
        self.name = name
        self.width = width
        self.height = height
        self.parent = parent

    def area(self, scale=1, offset=0):
        return self.width * self.height * scale + offset

class Button(Widget):
    def __init__(self, label, **kwargs):
        super().__init__(**kwargs)
        self.label = label

    def area(self, offset=1, scale=10):
        return Widget.area(self, **{"scale": scale, "offset": offset})

class Link(Button):
    def __init__(self, *args, **kwargs):
        super().__init__(*args, **kwargs)
        self.name = "link"

items = [Widget(), Button("ok"), Button("go", width=3, height=4), Link("up", height=5), Widget(*["w"]), Widget("x", *[2, 3])]
for item in items:
    print(item.name, item.width, item.height, item.area(), item.area(*[2, 3]), item.area(**{"scale": 5}), item.parent is None)
nodes = [Widget("n"), Widget("m")]

def names(first, second=None):
    return first.name + (second.name if second is not None else "-")

print(names(*nodes), names(*nodes[:1]), names(**{"first": nodes[1], "second": None}))

def grow(into, *, extra=1):
    into.append(extra)
    return len(into)

lists = [[1], [2]]
print(grow(*lists[:1]), grow(*lists[1:], extra=5), lists, grow(**{"into": lists[0]}), lists)

def nothing():
    return "nothing"

print(nothing(*xs[:0]), nothing(**{}))
