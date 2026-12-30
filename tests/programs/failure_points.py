# Runs the same code again and again. Each time, a later call of t() fails, so
# that every place where an error can strike gets its turn.

class Failure(Exception):
    def __init__(self, at):
        self.at = [at]


class Counter:
    calls = 0
    limit = 0


log = []


def t(x):
    Counter.calls += 1
    if Counter.calls == Counter.limit:
        raise Failure("call " + str(Counter.calls))
    return x


def s(x):
    return t("s" + str(x))


class Node:
    kind = "node"

    def __init__(self, name, next):
        self.name = t(name)
        self.next = next
        self.tags = [s(name)]

    def label(self, prefix):
        return t(prefix) + self.name

    def __add__(self, other):
        return Node(self.name + t(other.name), self)

    def __radd__(self, other):
        return Node(t(other) + self.name, None)

    def __eq__(self, other):
        return t(self.name) == other.name

    def __lt__(self, other):
        return self.name < other.name

    def __str__(self):
        return t("<") + self.name + ">"

    def __len__(self):
        return t(len(self.name))

    def __getitem__(self, i):
        return self.tags[t(i)]

    def __setitem__(self, i, tag):
        self.tags[t(i)] = tag

    def __contains__(self, tag):
        return tag in self.tags


class Leaf(Node):
    def label(self, prefix):
        return t(prefix + "leaf ") + self.name


class Guard:
    def __init__(self, name, quiet):
        self.name = name
        self.quiet = quiet

    def __enter__(self):
        return s(self.name)

    def __exit__(self, kind, error, trace):
        log.append(self.name + str(kind is None))
        t(0)
        return self.quiet


def containers(d):
    a = [s(1), s(2), s(3)]
    b = (s(1), [s(2)], (s(3), t(4)))
    d[s("k")] = [s("v")]
    d["sk"][t(0)] = s("w")
    d["sk"][t(0)] += s("x") + s("y")
    d["sk"] += [s("z")]
    a[t(0)], a[t(1)] = s("p"), s("q")
    c, (e, f) = s("c"), (s("e"), [s("f")])
    (g, h) = [s("g"), s("h")]
    text = s("t")
    text = text + s(1) + s(2)
    text += s(3) + c + e + g + h
    return s(text + a[t(0)][t(1)] + b[1][0] + f[0]) + ",".join([s(x) for x in a if t(True)])


def objects(n):
    node = Leaf(s("a"), None) + Node(s("b"), None)
    node = s("r") + node
    node.name += s("!") + node.kind
    node.name += node.tags[t(0)]
    node.tags += [s("tag")]
    node.tags[t(0)] += s("more")
    node[0] = s("set")
    node.next = Leaf(node.label(s("x")), Node(s("deep"), node.next))
    nodes = [node, node.next, Node(s("c"), None)]
    nodes.sort()
    found = [x.label(s("in ")) for x in nodes if s("tag") in x or node[0] == s("set")]
    return f"{node} {node.next:} {len(node)} {s(1):>5} {nodes[t(0)] == nodes[t(1)]}" + str(max(nodes)) + found[0]


def flow(n):
    out = []
    for i, x in enumerate([s(i) for i in range(3)]):
        for k, v in {s(x): s(i)}.items():
            try:
                with Guard("g" + s(i), n % 2 == 0) as g, Guard("h", False):
                    out.append(g + k + v)
                    if t(i) == 1:
                        continue
                    if i == 2:
                        return s(x) + s(k)
                    out.append(s("end"))
            except Failure as e:
                out.append(s(e.at[0]))
                if t(i) == 1:
                    raise
                break
            finally:
                out.append(s("finally"))
                if t(i) == 5:
                    return s("never")
        else:
            out.append(s("else"))
    return s("fell through") + str(out)


def values(n):
    x = s(1) if t(n) > 5 else s(2)
    y = (s("") and s(3)) or s(4)
    small = min(s(1), s(0), s(2))
    pairs = sorted([(s(i % 3), [s(i)]) for i in range(4)])
    table = {s(i): {s(j): (s(i), t(j)) for j in range(2)} for i in range(2)}
    total = 0
    for name, (one, two) in zip([s("m"), s("n")], [(s(1), t(1)), (s(2), t(2))]):
        total += t(two) * len(name + one)
    table.setdefault(s("d"), {s("e"): (s("f"), t(1))})
    cut = [s(1), s(2), s(3)][t(1):t(3)]
    print(x, y, s(small), end=s("\n"), sep=s("|"))
    print(s(1) in cut, s(1) < s(2) < s(3), s(1).replace(s(1), s(2)), cut * t(2), [s(1)] + [s(2)])
    return str(pairs) + str(table) + str(total)


def nested_return(n):
    for i in range(2):
        try:
            try:
                return s("first")
            finally:
                try:
                    out = s("inner")
                    if i == 0:
                        continue
                finally:
                    log.append(s("deep"))
        except Failure as e:
            log.append(e.at[0])
        finally:
            log.append(s("last"))
    return s("done")


def many(first, *rest, sep=t("sep"), **named):
    out = t(first) + sep
    for x in rest:
        out += t(x)
    for k, v in named.items():
        out += k + t(v)
    return out


class Options:
    def __init__(self, name, *rest, size=2, extra=[t("extra")], **named):
        self.name = t(name)
        self.rest = [s(x) for x in rest]
        self.named = named
        self.extra = extra
        self.size = size

    def show(self, a, b=(t("d"), 1), *, c="c"):
        return t(a) + b[0] + c + self.name + str(self.named) + str(self.rest)


class Small(Options):
    def show(self, a, b=(t("e"), 2), *, c="small"):
        return t(c) + super().show(s(a), b, c=s("sup"))


class Named(Failure):
    def __init__(self, a, *rest, b="b"):
        super().__init__(t(a) + b)
        self.rest = rest


def pair():
    return (s("p"), s("q"))


def arguments(n):
    out = [many(s(1)), many(s(1), s(2), s(3), sep=s("|")), many(*pair(), x=s("x"), y=s("y"))]
    out.append(many(sep=s("first"), first=s("second")))
    a = Options(s("a"), s("r"), k=s("v"), size=t(3))
    b = Small(s("b"), *pair(), extra=[s("own")])
    for x in [a, b]:
        out.append(x.show(s("x"), c=s("y")))
        out.append(x.show(s("x"), (s("z"), t(4))) + x.extra[0])
    try:
        raise Named(s("n"), s("m"), b=s("o"))
    except Named as e:
        out.append(str(e) + repr(e) + e.rest[0] + e.at[0])
    print(*pair(), *out, sep=s(","))
    return ",".join(out)


def unpacked(n):
    xs = [s("i"), s("j")]
    d = {s("size"): s("big"), "k": s("l")}
    out = [spread(*xs), spread(s("w"), *xs[1:], c=s("c")), spread(s("v"), **{"b": s("b")}), spread(*[s(x) for x in xs])]
    out.append(many(s("u"), **d) + spread("a", "b", **{x: s(x) for x in ["c"]}))
    out.append(many(s("t"), z=s("z"), **d))
    for count in range(5):
        try:
            out.append(spread(*[s(i) for i in range(count)]))
        except TypeError as e:
            out.append(t(str(e)))
        try:
            out.append(spread(s("o"), **{x: s(x) for x in "bcxa"[:count]}))
        except TypeError as e:
            out.append(t(str(e)))
    return ",".join(out)


class Truth:
    def __init__(self, value):
        self.value = value

    def __bool__(self):
        return t(self.value)

    def __str__(self):
        return s("truth")

    def __invert__(self):
        return Truth(not t(self.value))

    def __and__(self, other):
        return Truth(t(self.value) and other.value)


def syntax(n):
    node = Node("node", None)
    slots = [s("0"), s("1")]
    a = slots[t(0)] = node.name = b = s("chain")
    (c, slots[t(1)]) = whole = pair()
    first, *rest = [s(i) for i in range(3)]
    slots[t(0)], *node.tags, last = [s(i) for i in range(4)]
    one, *some = (s("one"), s("two"), s("three"))
    if (name := s("named")) and len(more := name + s("more")) > t(3):
        a += name + more
    pairs = (s("p"), t(1)) + (s("q"), [s("r")])
    tail = pairs[1:]
    texts = "%s-%5s-%d-%r" % (Truth(True), s("%"), t(4), [s("list")]) + "%(k)s" % {s("k")[1:]: s("dict")}
    truth = [Truth(True), Truth(False), ~Truth(True), Truth(True) & Truth(False)]
    flags = str(any(truth[1:])) + str(all(truth[:t(1)])) + str(divmod(t(7), t(2)))
    parts = s("a,b,c").rsplit(t(","), t(1)) + [x for x in s("k=v").partition(t("="))] + [s("wide").center(t(9), t("*"))]
    del slots[t(1)], a
    back = [x for x in reversed([s(1), s(2)])] + [s(i) for i in reversed(range(t(2)))] + parts[::t(-2)]
    return str((b, c, whole, first, rest, last, one, some, tail, texts, flags, parts, back, slots, node.tags))


def spread(a, b=t("bb"), c=t("cc")):
    return t(a) + b + c


def run(which, limit):
    Counter.calls = 0
    Counter.limit = limit
    try:
        if which == 0:
            return containers({"sk": [""]})
        if which == 1:
            return objects(limit)
        if which == 2:
            return flow(limit)
        if which == 3:
            return values(limit)
        if which == 4:
            return arguments(limit)
        if which == 5:
            return unpacked(limit)
        if which == 6:
            return syntax(limit)
        return nested_return(limit)
    except Failure as e:
        return "failed at " + e.at[0] + repr(e)


for which in range(8):
    limit = 0
    while True:
        limit += 1
        result = run(which, limit)
        print(which, limit, result)
        if Counter.calls < limit:
            break
print(log)
