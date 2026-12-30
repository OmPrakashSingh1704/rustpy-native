import datetime
import json
from collections import Counter

print(json.dumps(None), json.dumps(True), json.dumps("a"), json.dumps(5), json.dumps(2.0), json.dumps([]), json.dumps({}))
print(json.dumps([1, 2.5, "a", None, [True, {"b": []}]]), json.dumps((1, "a")), json.dumps([(1, 2), (3, 4)]))
print(json.dumps({1: "a", 2: "b"}), json.dumps({True: 1}), json.dumps({None: 1}, sort_keys=True), json.dumps({1.5: 2, float("inf"): 3}))

# Numbers
print(json.dumps([10 ** 30, -(2 ** 63), 2 ** 63]))
print(json.dumps([1e100, -0.0, 1e-7, 1e16, 0.1 + 0.2, 1e22, 5e-324, 123456789.125]))
print(json.dumps([float("nan"), float("inf"), float("-inf")]))
for value in (float("nan"), float("-inf")):
    try:
        json.dumps([1.5, value], allow_nan=False)
    except ValueError as error:
        print(error)

# Texts
text = "é😀 \"\\/ \n\r\t\b\f \x00\x1f\x7f \u2028"
print(json.dumps(text))
print(json.dumps(text, ensure_ascii=False) == json.dumps(text, ensure_ascii=False).strip(), json.dumps("é😀", ensure_ascii=False))
print(json.dumps({"é": 1}), json.dumps({"é": 1}, ensure_ascii=False))

# Options
data = {"b": [1, [2, 3], {}], "a": {"y": None, "x": []}, "c": ()}
print(json.dumps(data, indent=2))
print(json.dumps(data, indent=0, sort_keys=True))
print(json.dumps(data, indent="--", separators=(";", "=")))
print(json.dumps(data, separators=(",", ":")), json.dumps(data, sort_keys=True))
print(json.dumps({10: 1, 9: 2, -1: 3}, sort_keys=True))
print(json.dumps({(1, 2): 3}, skipkeys=True), json.dumps({"a": {(1, 2): 3}}, skipkeys=True, indent=1))
try:
    json.dumps({1: 1, "a": 2}, sort_keys=True)
except TypeError as error:
    print(error)


# Other types
class Point:
    def __init__(self, x, y):
        self.x = x
        self.y = y


def encode(value):
    if isinstance(value, Point):
        return {"x": value.x, "y": value.y}
    raise TypeError(f"cannot write {type(value).__name__}")


print(json.dumps([Point(1, 2.5), Point(3, None)], default=encode))
print(json.dumps({"p": Point(1, 2)}, default=lambda p: [p.x, p.y], indent=1))
print(json.dumps({"day": datetime.date(2024, 2, 29)}, default=str), json.dumps({"s": {3, 1, 2}}, default=sorted))
print(json.dumps(Counter("hello")))


def fails(run):
    try:
        run()
    except TypeError as error:
        print(error)


fails(lambda: json.dumps(Point(1, 2)))
fails(lambda: json.dumps([{1, 2}]))
fails(lambda: json.dumps({"a": b"x"}))
fails(lambda: json.dumps(1j))
fails(lambda: json.dumps({(1, 2): 3}))
fails(lambda: json.dumps([b"x"], default=encode))
