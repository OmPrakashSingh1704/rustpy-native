# iter with a function, attributes of generators, and values of several types.
import random


def show_iter_value():
    class R:
        def __init__(self, n): self.n = n
        def read(self):
            self.n -= 1
            return self.n
    r = R(4)
    for x in iter(r.read, 0): print(x)
    it = iter(lambda: 1, 1)
    print(list(it), type(it).__name__, next(iter(R(5).read, 0)), next(it, None))
    class F:
        def __init__(self, t): self.t = t
        def read(self, n):
            r = self.t[:n]; self.t = self.t[n:]
            return r
    f = F("abcdefg")
    print([c for c in iter(lambda: f.read(3), "")])


show_iter_value()


def show_iter_next_loops():
    it = iter(int, 1)
    print(next(it), next(it))
    vals = [3, 2, 1]
    print(list(iter(vals.pop, 2)), vals)


show_iter_next_loops()


def show_gen_attrs():
    def g(n):
        yield n
        yield n + 1
    it = g(1)
    print(it.gi_frame is None, it.gi_frame is not None, it.gi_running, it.gi_suspended, it.__name__, it.__qualname__)
    next(it); print(it.gi_suspended)
    list(it); print(it.gi_frame is None, it.gi_suspended, it.gi_running)
    global m

    def me():
        yield m.gi_running
    m = me()
    print(next(m))
    x = (i for i in [1]); print(x.__name__, x.__qualname__)
    def out():
        def inner(): yield 1
        return inner()
    print(out().__qualname__, out().__name__)


show_gen_attrs()


def show_yield_lambda():
    f = lambda: (yield 1)
    h = lambda n: [(yield n), (yield n + 1)]
    print(list(f()), list(h(2)), type(f()).__name__)
    g = h(5); print(next(g), g.send(1))
    try: g.send(2)
    except StopIteration as e: print(e.value)


show_yield_lambda()


def show_in_iterator():
    def g(): yield 1; yield 2; yield 3
    it = g()
    print(2 in it, list(it), 5 in g(), "a" in iter("abc"), 3 not in g())
    it = iter([1, 2, 3]); print(2 in it, 2 in it)
    z = zip([1, 2], "ab"); print((2, "b") in z)


show_in_iterator()


def show_next_default_other():
    it = iter([1]); print(next(it, None), next(it, None), next(it, "end"))
    class E: pass
    def g(): yield E()
    i = g(); print(next(i, 0) != 0, next(i, 0), next(i, (1, 2)))


show_next_default_other()


def show_stop_value():
    def g():
        yield 1
        return "done"
    i = g(); next(i)
    try: next(i)
    except StopIteration as e: print(e.value, e.args)
    def h(n):
        yield 0
        if n: return n
    for n in (0, 4):
        i = h(n); next(i)
        try: next(i)
        except StopIteration as e: print(e.value)
    e = StopIteration(5); print(e.value); print(StopIteration().value)


show_stop_value()


def show_yield_types():
    def g():
        yield 1
        yield "a"
        yield [1, 2]
        yield None
    for x in g(): print(x, type(x).__name__)
    print(list(g()), dict(enumerate(g())))
    def tokens(s):
        for c in s:
            if c.isdigit(): yield int(c)
            else: yield c
    print([t for t in tokens("1+2")], sum(t for t in tokens("1+2") if isinstance(t, int)))


show_yield_types()


def show_range_name():
    def f(range): return sum(x for x in range)
    print(f([1, 2]), list(x for x in range(3)))


show_range_name()
