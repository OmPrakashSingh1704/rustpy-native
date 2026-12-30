# Like failure_points.py, for functions as values: each time, a later call of
# t() fails, and nothing may leak.

class Failure(Exception):
    def __init__(self, at):
        self.at = [at]


class Counter:
    calls = 0
    limit = 0


def t(x):
    Counter.calls += 1
    if Counter.calls == Counter.limit:
        raise Failure("call " + str(Counter.calls))
    return x


def s(x):
    return t("s" + str(x))


class Item:
    def __init__(self, name):
        self.name = t(name)
        self.show = lambda text: t(text) + name

    def label(self, prefix, end="."):
        return t(prefix) + self.name + end

    def __lt__(self, other):
        return t(self.name) < other.name


def closures(n):
    text = s(n)
    parts = [s("a")]

    def add(more, sep=s("-")):
        nonlocal text
        text += sep + t(more)
        parts.append(text + s("p"))
        return len(parts)

    def both(a, b):
        return add(t(a)) + add(t(b), s("+"))

    return str(both(s("x"), s("y"))) + text + str(parts) + (lambda q, r=s("r"): t(q) + r + text)(s("z"))


def keys(n):
    words = [s("pear"), s("fig"), s("apple")]
    words.sort(key=lambda w: (t(len(w)), s(w)))
    best = max(words, key=lambda w: s(w)) + min(s("k"), s("l"), key=t)
    items = sorted([Item("c"), Item("a")], key=lambda item: item, reverse=t(True))
    counts = {s("m"): 3, s("n"): 1}
    order = sorted(counts, key=counts.get)
    return str(words) + best + "".join([item.name for item in items]) + str(order)


def sort_in_place(n):
    items = [Item("c"), Item("a")]
    try:
        items.sort(key=lambda item: Item(item.name + "!"))
    except Failure as e:
        return "kept " + str(len(items)) + e.at[0]
    return "".join([item.name for item in items])


def lazy(n):
    found = [x + s("m") for x in map(lambda a, b: t(a) + b, [s(1), s(2)], [s(3), s(4), s(5)])]
    kept = list(filter(lambda x: t(x) != "s2", map(s, [1, 2, 3])))
    for i, x in enumerate(filter(None, [s(1), "", s(2)])):
        found.append(t(x) + str(i))
    return str(found) + str(kept)


def logged(prefix):
    def decorate(f):
        def wrapper(*args, **kwargs):
            return t(prefix) + f(*args, **kwargs) + s(f.__name__)
        return wrapper
    return decorate


def decorated(n):
    @logged(s("log"))
    def join(a, b="b", *rest, c="c", **more):
        return t(a) + b + str(rest) + c + str(more)
    given = {"b": s("dict")}
    return join(s(1)) + join(s(1), s(2), s(3), c=s(4), d=s(5)) + join(s("u"), **given)


def values(n):
    item = Item(s("i"))
    label = item.label
    table = {s("one"): lambda x: t(x), s("two"): s}
    chosen = item.show if t(n) > 0 else None
    texts = [f(s("v")) for f in table.values()]
    make = Item
    if chosen:
        texts.append(chosen(s("w")))
    texts += [label(s("l")), label(s("l"), end=s("e")), make(s("new")).name, Item.label(item, s("un"))]
    texts.append(str.upper(s("up")) + (s("lo").title)())
    grid = [[(lambda: s(i) + s(j)) for j in range(2)] for i in range(2)]
    return str(texts) + grid[0][1]() + grid[1][0]()


def missing(n):
    f = None
    if n < 0:
        f = s
    try:
        return f(s("arg") + s("ument"))
    except TypeError as e:
        return str(e) + s("!")


def run(which, limit):
    Counter.calls = 0
    Counter.limit = limit
    try:
        if which == 0:
            return closures(limit)
        if which == 1:
            return keys(limit)
        if which == 2:
            return sort_in_place(limit)
        if which == 3:
            return lazy(limit)
        if which == 4:
            return decorated(limit)
        if which == 5:
            return values(limit)
        return missing(limit)
    except Failure as e:
        return "failed at " + e.at[0]


for which in range(7):
    limit = 0
    while True:
        limit += 1
        result = run(which, limit)
        print(which, limit, result)
        if Counter.calls < limit:
            break
