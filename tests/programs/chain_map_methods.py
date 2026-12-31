# ChainMap methods as in CPython: keywords, pop, setdefault and items() with
# a Counter, | with other types, and the name of a subclass
from collections import ChainMap, Counter


c = ChainMap({"a": 1}, {"b": 2})
print(c.get(key="a"), c.get("z", default=5), c.pop(key="a"), c.new_child(m={"n": 0}))
try:
    c.pop("q", 1, 2)
except TypeError as error:
    print("TypeError", error)


counts = ChainMap(Counter("ab"))
print(counts.setdefault("z", 7), counts, ("q", 0) in counts.items())


try:
    print(ChainMap({"a": 1}) | [("b", 2)])
except TypeError as error:
    print("TypeError", error)


print({"a": 1, "b": 0} | ChainMap({"b": 2}, {"c": 3}))

class Settings(ChainMap):
    pass


print(Settings({"a": 1}, {"b": 2}))
