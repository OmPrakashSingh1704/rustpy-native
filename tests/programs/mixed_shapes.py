class Circle:
    def __init__(self, r):
        self.r = r
        self.tag = None
    def area(self):
        return 3 * self.r
    def __repr__(self):
        return f"Circle({self.r})"

class Square:
    def __init__(self, s):
        self.s = s
        self.tag = 1
    def area(self):
        return self.s * self.s

shapes = [Circle(2), Square(3), Circle(1.5)]
for s in shapes:
    print(s.area())
    s.tag = "seen"
print(sum(s.area() for s in shapes), [s.tag for s in shapes])
print(shapes[0], isinstance(shapes[1], Square), isinstance(shapes[1], (Circle, int)))
for s in shapes:
    if isinstance(s, Circle):
        print("c", s.r)
    else:
        print("s", s.s)

def flatten(x):
    out = []
    for i in x:
        if isinstance(i, list):
            out.extend(flatten(i))
        else:
            out.append(i)
    return out
print(flatten([1, [2, [3, "x"]], "y", [4.5]]))

def show(v):
    if v is None:
        return "nothing"
    elif isinstance(v, bool):
        return "bool"
    elif isinstance(v, (int, float)):
        return "number %s" % (v + 1)
    elif isinstance(v, str):
        return "text " + v.upper()
    elif isinstance(v, dict):
        return "dict " + ",".join(f"{k}={show(w)}" for k, w in v.items())
    return "list " + " ".join(show(w) for w in v)
print(show([1, 2.5, "a", None, True, [1, "b"], {"q": 1, "r": "s"}]))

class Box:
    def __init__(self, value):
        self.value = value
    def get(self):
        return self.value
a, b = Box(1), Box("x")
a.value = [1, 2]
print(a.get(), b.get(), a.value, b.value)
b.value += "y" if isinstance(b.value, str) else [3]
a.value += [3]
print(a.value, b.value)
