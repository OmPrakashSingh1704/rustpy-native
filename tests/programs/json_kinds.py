import json
from collections import OrderedDict, namedtuple
from enum import IntEnum
P = namedtuple("P", "a b")
class L(IntEnum): X = 1
print(json.dumps([None, 1]), json.dumps([1.5, None]), json.dumps([True, None]), json.dumps((1, (2, "a"), None)), json.dumps({1: [None, 2 ** 70]}))
print(json.dumps(P(1, "x")), json.dumps([L.X, 2]), json.dumps({"a": L.X}), json.dumps({None: 1, True: 2, 1.5: 3, 7: 4}))
o = OrderedDict([("b", 1), ("a", 2)])
print(json.dumps(o), json.dumps({"x": {"y": {}}}, indent=1), json.dumps({"b": 1, "a": 2}, sort_keys=True), json.dumps({2: 1, 1: 2}, sort_keys=True))
for f in [lambda: json.dumps([{1, 2}]), lambda: json.dumps({"a": b"x"}), lambda: json.dumps([float("nan")], allow_nan=False)]:
    try: print(f())
    except (TypeError, ValueError) as x: print(x)
print(json.dumps([1, {2, 3}], default=lambda v: list(v)), json.dumps("a"), json.dumps(3), json.dumps(None))
