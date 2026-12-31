# collections.ChainMap: several dicts as one
from collections import ChainMap, Counter, defaultdict

defaults = {"color": "red", "user": "guest", "size": "m"}
given = {"user": "ada"}
c = ChainMap(given, defaults)
print(c["user"], c["color"], c.get("size"), c.get("shape"), c.get("shape", "round"))
print(len(c), list(c), "user" in c, "shape" in c, bool(c), bool(ChainMap({"a": "b"}).parents))
print(c)
print(c.keys(), list(c.values()), list(c.items()))
print(c.values(), c.items())
print(len(c.keys()), "color" in c.keys(), "red" in c.values(), ("user", "ada") in c.items(), ("user", "guest") in c.items())
c["color"] = "blue"
print(c.maps, defaults["color"])
del c["color"]
print(c["color"], c.maps)
try:
    del c["size"]
except KeyError as e:
    print("KeyError", e)
try:
    c["shape"]
except KeyError as e:
    print("KeyError", e)
print(c.pop("user"), c.pop("user", "none"), c.maps)
try:
    c.pop("user")
except KeyError as e:
    print("KeyError", e)
try:
    c.popitem()
except KeyError as e:
    print("KeyError", e)
print(c.setdefault("size", "xl"), c.setdefault("shape", "round"), c.maps)
child = c.new_child()
child["color"] = "green"
print(child, child.parents, child["color"], c["color"])
other = c.new_child({"user": "bob"})
print(other["user"], other.maps[1] is c.maps[0], len(other.maps))
copied = c.copy()
copied["user"] = "eve"
print(copied, c, copied.maps[1] is c.maps[1])
c.update({"user": "joe"})
c |= {"color": "black"}
print(c, c == {"user": "joe", "color": "black", "size": "m", "shape": "round"}, c == ChainMap(dict(c)))
print(c | {"size": "s"}, c.maps[0])
c.clear()
print(c, len(c), c.parents.parents)
for key, value in ChainMap({"a": "1"}, {"b": "2", "a": "3"}).items():
    print(key, value)
print(sorted(ChainMap({"b": "x"}, {"c": "y", "a": "z"})), list(ChainMap({"x": "1"}, {"y": "2", "x": "5"}).values()))
print(dict(ChainMap({"ab": "1"}, {"cd": "2"})), dict(c.new_child({"xy": "z"})))


class Mapping:
    # dict() uses keys() and [], as for any mapping
    def keys(self):
        return ["no", "on"]

    def __getitem__(self, key):
        return key.upper()


print(dict(Mapping()))

# Each place that makes a ChainMap has a copy of the class, so they can hold
# values of different types.
numbers = ChainMap({"x": 1}, {"y": 2, "x": 5})
floats = ChainMap({3: 1.5}, {1: 2.5, 2: 0.5})
print(sum(numbers.values()), sorted(floats), numbers.items(), dict(numbers), numbers.new_child({"z": 9}))
counts = ChainMap(Counter("aab"), Counter("bc"))
groups = ChainMap(defaultdict(list), {"k": [1]})
print(counts["a"] + counts["z"], groups["k"], numbers.parents, floats == {3: 1.5, 1: 2.5, 2: 0.5})
