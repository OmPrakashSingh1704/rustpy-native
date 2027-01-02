def o(k): return b"ab" if k else None
def s(k): return "ab" if k else None
for f in (s,):
    for k in (1, 0):
        try: print(f(k) + "c", f(k) * 2, 2 * f(k), "c" + f(k))
        except TypeError as e: print(e)
for g in (lambda k: o(k) + b"c", lambda k: o(k) * 2, lambda k: 2 * o(k), lambda k: b"c" + o(k)):
    for k in (1, 0):
        try: print(g(k))
        except TypeError as e: print(e)


def sure(v):
    if isinstance(v, int):
        return b"q"
    raise ValueError("f")


def maybe(v, k):
    return sure(v) if k else b"x"


x = maybe("s", 0)
print(x + b"a", maybe(1, 1) * 3)
n = 3
print(b"ab" + bytes(8 - n))
