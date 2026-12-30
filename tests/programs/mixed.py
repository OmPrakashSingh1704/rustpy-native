# Arguments together with slices, :=, del and starred targets.
def f(a, b=2, *rest, c=3, **more):
    first, *others = (a, b)
    return f"{a} {b} {rest} {c} {more} {first} {others}"


t = (1, 2, 3, 4)
print(f(*t[1:]), f(*t[::-1], c=5), f(*(1,) + t[2:]), f(c=1, a=0))
print(f(n := 5, n + 1), n, f(*(m := (7, 8))), m)
print(*reversed([1, 2, 3]), *"a b".split(), sep="-")
print(*enumerate("ab"), *{"k": 1}.items(), *range(2))
print(*t[::2], *[x << 1 for x in (1, 2)], end="!\n")


def grow(item, items=None):
    if items is None:
        items = []
    items.append(item)
    result = items[::-1]
    del items
    return result


print(grow(1), grow(2, [1]), grow("a" * 2))


def again(x=None):
    x = "v" + "w"
    print(x)
    del x
    x = "z" * 2
    return x


print(again())


def total(*numbers, scale=1 << 2):
    result = 0
    while numbers and (n := result) < 5:
        result = n + sum(numbers) * scale
    return result


print(total(1, 2), total(), total(3, scale=round(1.6)))


class Shape:
    def __init__(self, *size, name="none" + "!"):
        self.width, *self.rest = self.size = size
        self.name = label = name.title()
        self.label = label[::-1]

    def __invert__(self):
        return Shape(*self.size[::-1], name="~" + self.name)

    def show(self, fmt="%s:%s"):
        return fmt % (self.name, self.size)


s = Shape(1, 2, name="box")
print(s.show(), (~s).show(fmt="%r/%s"), s.label, s.width, s.rest)


def pick(values, key=None):
    if key is None:
        *_, last = values
        return last
    if (found := values.count(key)) and found > 1:
        return found
    return -1


print(pick([1, 2, 2]), pick([1, 2, 2], 2), pick([1, 2], key=1))


def lengths(**options):
    out = []
    for k, v in reversed(options.items()):
        out.append("%s=%d" % (k, len(v)))
    return out


print(lengths(a="x", bc="yz" * 2))
flags = {"a": 1}
del flags["a"]
print(any(flags), pow(2, 5, 7), divmod(9, 4))


def spread(a, b, c=0):
    return "%s/%s/%s" % (a, b, c)


values = [4, 5, 6]
print(spread(*values[::-1]), spread(*(w := values[1:])), w, spread(*[x for x in values if x & 1 == 0]))
print(spread(**{"a": 1, "b": 2}), spread(1, *values[:1]))
first, *values = values
print(spread(*values), first)
