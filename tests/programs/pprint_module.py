# basic
from pprint import pprint, pformat, pp
import pprint as P
print(pformat([1, 2, 3]), pformat({"b": 1, "a": 2}), pformat("x"), pformat((1,)), pformat({3, 1, 2}), pformat(set()), pformat(frozenset([2, 1])), pformat(None), pformat(1.5))
pprint({"name": "x" * 30, "list": list(range(30)), "nested": {"k" + str(i): i * 1000 for i in range(8)}})
pp({"b": list(range(40)), "a": 1})
pprint([["a" * 20, "b" * 20, "c" * 20], ["d" * 20] * 3, ["e"]])
pprint(list(range(50)), compact=True)
pprint(list(range(50)), compact=True, width=40)
pprint([[1, [2, [3, [4]]]]], depth=2)
pprint({"a": {"b": {"c": 1}}}, depth=1)
pprint({"a": [1, 2, 3], "b": (4, 5)}, width=10)
pprint({"a": [1, 2, 3], "b": (4, 5)}, width=10, indent=4)
pprint((1,), width=1); pprint(("aaaa",), width=1)
pprint("word " * 30)
pprint(["word " * 30, "x\ny\n" * 20], width=40)
pprint({"k": "word " * 30}, width=40)
pprint({1000000: 1234567, 2: 1000}, underscore_numbers=True)
pprint({"b": 1, "a": 2, "c": [3, 1]}, sort_dicts=False)
pprint({(1, 2): "x", (0, 1): "y"})
print(P.isreadable([1]), P.saferepr({"b": 1, "a": 2}), P.isrecursive([1]))

# types
from pprint import pprint
from collections import OrderedDict, defaultdict, Counter, deque, namedtuple
from dataclasses import dataclass, field
pprint(OrderedDict([("b", 1), ("a", 2)])); pprint(defaultdict(int, {"b": 1, "a": 2})); pprint(Counter("hello")); pprint(deque([1, 2], 5))
pprint(OrderedDict([("b" * 30, 1), ("a" * 30, 2), ("c" * 30, 3)]))
pprint(defaultdict(list, {"b" * 30: [1], "a" * 30: [2], "c" * 30: [3]}))
pprint(Counter({"b" * 30: 1, "a" * 30: 2, "c" * 30: 3}))
pprint(deque(["a" * 30, "b" * 30, "c" * 30])); pprint(deque(["a" * 30, "b" * 30, "c" * 30], 7))
N = namedtuple("N", "x y"); pprint(N(1, 2)); pprint([N("a" * 40, "b" * 40)])
@dataclass
class D:
    name: str
    items: list[int] = field(default_factory=list)
    hidden: int = field(default=3, repr=False)
pprint(D("n", [1, 2])); pprint(D("n" * 40, list(range(30)))); pprint([D("n" * 40, list(range(5))), D("m", [])])
class C:
    def __repr__(self): return "<C>"
pprint([C()] * 30)
pprint(b"abc" * 50); pprint(bytearray(b"abc" * 40)); pprint({"x": b"abc" * 30}, width=40)
pprint({i: str(i) * 10 for i in range(8)}); pprint(set("abcdefghijklmnopqrstuvwxyz")); pprint(frozenset(range(40)), width=50)
pprint([1.5, None, True, "q", 2 + 3j])

# stream
import pprint, io, sys
p = pprint.PrettyPrinter(indent=2, width=30)
p.pprint({"a": [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12]})
print(p.pformat([1, 2]))
pprint.pprint([1, 2], stream=sys.stdout)
pprint.pprint([1], sys.stdout)
