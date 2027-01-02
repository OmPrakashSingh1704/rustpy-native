def one(a): return a
def two(a, b=1, *, c=0): return a + b + c
def three(a, b, d): return a * b * d
for f in [one, two, three]:
    try: print(f(1))
    except TypeError as e: print(e)
    try: print(f(1, 2))
    except TypeError as e: print(e)
    try: print(f(1, 2, 3))
    except TypeError as e: print(e)
    try: print(f(1, c=3))
    except TypeError as e: print(e)
class A:
    def __init__(self, x): self.x = x
class B:
    def __init__(self): self.x = 0
for c in (A, B):
    try: print(c(4).x)
    except TypeError as e: print(e)
