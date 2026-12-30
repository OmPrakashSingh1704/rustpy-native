# Exceptions with their arguments, together with other features.
import re
from collections import namedtuple, Counter

P = namedtuple("P", "x y")


def parse(text, *kinds):
    class ParseError(Exception):
        def __init__(self, text, at=0):
            super().__init__(text, at)
            self.at = at

    failures = (ParseError, *kinds)
    try:
        m = re.fullmatch(r"(\d+),(\d+)", text)
        if m is None: raise ParseError(text, 3)
        a, b = map(int, m.groups())
        return P(a, b // (a - 1))
    except failures as e:
        return repr(e)


print(parse("4,9"), parse("x"), parse("1,2", ZeroDivisionError))


class Num:
    def __init__(self, n): self.n = n
    def __add__(self, other):
        if not isinstance(other, Num): return NotImplemented
        return Num(self.n + other.n)


try: Num(1) + "a"
except TypeError as e: print(e.args, e.__cause__)
try:
    try: Num(1) + 2
    except TypeError as e: raise ValueError(*["bad", "sum"]) from e
except ValueError as e: print(e.args, repr(e), type(e.__cause__).__name__)


from collections import deque

try: re.compile("a(")
except re.error as e: print(e, e.args, e.pos, e.msg)
Q = namedtuple("Q", "name n")


def f(*args):
    raise RuntimeError(*args)


for a in ([], ["one"], ["one", "two"]):
    try: f(*a)
    except RuntimeError as e: print(repr(e), e.args, len(e.args))
q = Q("a", 1)
try: raise KeyError(q)
except KeyError as e: print(e, e.args)
d = {Q("a", 1): 5}
try: print(d[Q("a", 1)], d[Q("b", 1)])
except KeyError as e: print(repr(e))


class Box:
    def __init__(self): self.items = [1, 2, 3]
    def __getitem__(self, i):
        if isinstance(i, slice): return self.items[i]
        if i > 2: raise IndexError(f"no item {i}")
        return self.items[i]


b = Box()
print(b[0:2])
try: b[7]
except (IndexError, KeyError) as e:
    print(e.args[0])
try: re.match("(a)", "a").group(3)
except IndexError as e: print(e, e.args)
x = [1, 2, 3, 4]
try: x[::2] = [1]
except ValueError as e: print(e.args)
short = deque([1])
short.pop()
try: short.pop()
except IndexError as e: print(e.args)


class Seq:
    def __init__(self, n): self.n = n
    def __getitem__(self, i):
        if not isinstance(i, slice):
            if i < 0: i += self.n
            if not 0 <= i < self.n: raise IndexError("out of range", i)
            return i * i
        else:
            start, stop, step = i.indices(self.n)
            return [self[k] for k in range(start, stop, step)]


s = Seq(5)
print(s[2], s[-1], s[1:4], s[::-2])
try: s[9]
except IndexError as e: print(e.args)
