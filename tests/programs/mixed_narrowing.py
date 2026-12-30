def deep(v):
    if isinstance(v, dict):
        for key in v:
            deep(v[key])
    elif isinstance(v, list):
        for item in v:
            deep(item)
    else:
        print(repr(v))
deep([1, "b"])
deep(["x", 2, [3, "q"]])
def kind(v):
    if isinstance(v, int): return v + 1
    if not isinstance(v, (list, str)): return "other"
    if isinstance(v, str) and len(v) > 1: return v * 2
    return len(v)
for v in [1, "ab", "c", [1], 2.5, None]: print(kind(v))
v = [1, "ab"][1]
while isinstance(v, str):
    print(v.upper())
    v = 5
print(v + 1)
def g(v):
    assert isinstance(v, str)
    return v.upper()
print(g(["a", 1][0]))
def h(v):
    if not isinstance(v, str): raise TypeError("no")
    return v.upper()
print(h(["a", 1][0]))
