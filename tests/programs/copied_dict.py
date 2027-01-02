import json, copy


class Point:
    def __init__(self, x, y):
        self.x = x
        self.y = y

    def fields(self):
        return self.__dict__


class Mixed:
    def __init__(self):
        self.name = "m"
        self.size = 2
        self.items = [1]


def show(d):
    for key in d: print(key, d[key])
    print(len(d), "x" in d, d.get("x"), sorted(d.keys()), list(d.items()))


def add(d, value):
    d["added"] = value
    d["x"] += 1
    d.update({"more": 7})
    d.setdefault("last", 9)
    d |= {"or": 1}
    del d["y"]
    print(d.pop("x"), d)
    return d


def options(**kw):
    kw["new"] = 1
    return kw


p = Point(1, 2)
show(p.fields())
print(json.dumps(p.fields()), json.dumps(Mixed().__dict__))
add(dict(p.fields()), 5)
add({**p.fields()}, 5)
add(p.fields().copy(), 5)
add(p.fields() | {"z": 3}, 5)
add({k: v for k, v in p.fields().items()}, 5)
add(copy.copy(p.fields()), 5)
add(copy.deepcopy(p.fields()), 5)
print(options(**p.fields()), options(**p.__dict__))
made = dict(p.__dict__)
made["q"] = 4
made.clear()
print(made, p.fields() == {"x": 1, "y": 2})
m = Mixed()
held = m.__dict__
held["items"].append(5)
print(m.items)
a, b = Point(3, 4), Point(0, 0)
b.__dict__.update(a.fields())
b.__dict__["x"] = 8
print(b.fields())
other = {}
other.update(a.fields())
other["k"] = 1
print(other)
