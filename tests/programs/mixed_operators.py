x = [1, "a", 2.5, None, [1], (1, 2), {"a": 1}]
def add(i, j):
    return x[i] + x[j]
for i in range(len(x)):
    for j in range(len(x)):
        try:
            print(i, j, add(i, j))
        except TypeError as e:
            print(i, j, "TypeError", e)
for i in range(len(x)):
    try: print(-x[i])
    except TypeError as e: print(e)
    try: print(len(x[i]))
    except TypeError as e: print(e)
    try: print(x[i][0])
    except (TypeError, KeyError) as e: print(type(e).__name__, e)
    try: print(x[i] * 2)
    except TypeError as e: print(e)
    try: print(x[i] < 2)
    except TypeError as e: print(e)
    try: print(x[i].upper())
    except AttributeError as e: print(e)
    try: print(list(x[i]))
    except TypeError as e: print(e)
    try: print(abs(x[i]))
    except TypeError as e: print(e)
    try: print(int(x[i]))
    except (TypeError, ValueError) as e: print(e)
    try: print(1 in x[i])
    except TypeError as e: print(e)
    try: print(x[i][:1])
    except (TypeError, KeyError) as e: print(e)
    try: print(f"{x[i]:>5}")
    except TypeError as e: print(e)
print(x == [1, "a", 2.5, None, [1], (1, 2), {"a": 1}], x == x[:3], x.index("a"), x.count(1), 2.5 in x, "zz" in x, None in x)
x.remove(None)
print(x, x.pop(), x.pop(0))
try:
    sorted([1, "a"])
except TypeError as e:
    print(e)
print(sorted([3, 1.5, 2]), min(3, 1.5), max([1, 2.5]), max(1, 2.5, 2))
print({1, "a", 2.0} == {"a", 1, 2}, {1: "x", "y": 2}, {(1, "a"): 3})
k = {1: "x", "y": 2, 2.5: None}
print(k[1], k["y"], k.get("z", 7), k.get(2.5), 2.5 in k, k.get("y", "no"))
del k["y"]
k[None] = 5
print(k, len(k), list(k.values()), list(k.items()))
m = {"a": 1}
print(m.get("a", "none"), m.get("b", "none"), m.pop("a", "gone"), m.pop("a", "gone"), m)
