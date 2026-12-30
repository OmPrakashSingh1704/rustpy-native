z = 3 + 4j
w = complex(1.5, -2)
print(z, w, -z, +z, abs(z), z.real, z.imag, z.conjugate(), 2j, 0j, -0j, 1 + 0j, 1e20j, 1e-7 + 2.5j, complex(-0.0, 3), complex(0.0, -0.0))
print(z + w, z - w, z * w, z / w, z ** 2, z ** -1, z ** 5, 2 * z, z + 1, 1 - z, z / 2, 5 / z, 1.5 * z, True + z, 2**70 + z)
print(z == w, z == 3 + 4j, z != w, 3 + 0j == 3, 3 == 3 + 0j, 3.5 + 0j == 3.5, z == 3, 2**70 + 0j == 2**70)
print(hash(z), hash(3 + 0j), hash(1.5 - 2j), hash(0j), bool(z), bool(0j), not z)
print(complex("1+2j"), complex(" -1.5e3-2J "), complex("j"), complex("-j"), complex("3"), complex("(1-2j)"), complex("inf"), complex("nan+infj"), complex(), complex(5), complex(z), complex(1j, 2j))
print([z, w], (z, 1), {z: 1, w: 2}[3 + 4j], {z, w, z}, z in [w, z], [w, z].index(z), sum([z, w, 1j]), str(z), repr(w), f"{z}|{z!r}|{z:.2f}|{z:>20}|{w:+.3e}|{z:g}|{z:,}|{z:.3}|{2j:.1f}|{2j:<9}|")
print(type(z).__name__, isinstance(z, complex), isinstance(z, float), isinstance(3, complex))
def attempt(f):
    try: print(f())
    except Exception as e: print(type(e).__name__, e)
attempt(lambda: z / 0j)
attempt(lambda: 0j ** -1)
attempt(lambda: 0j ** 1j)
attempt(lambda: complex("1+"))
attempt(lambda: complex("abc"))
attempt(lambda: complex("1 + 2j"))
attempt(lambda: abs(complex(1e308, 1.7e308)))
attempt(lambda: complex(1e200, 1) ** 5)
attempt(lambda: f"{z:05}")
attempt(lambda: f"{z:=9}")
attempt(lambda: f"{z:d}")
def mandel(c):
    x = 0j
    for i in range(50):
        if abs(x) > 2: return i
        x = x * x + c
    return 50
print([mandel(complex(a / 10, b / 10)) for a in range(-20, 6, 3) for b in range(-10, 11, 4)])
n = None
xs = [z, None]
print(xs, xs[1] is None, xs[0] == z)
attempt(lambda: xs[1] * 2)
class P:
    def __init__(self): self.v = 1j
    def turn(self): self.v *= 1j; return self.v
p = P()
print([p.turn() for _ in range(5)])
z += 1
z *= 1j
print(z, float("nan") * 1j, complex(float("inf"), float("nan")))
print(complex(0j, 0.5j), complex(-0.0, 3j), complex(1, -0.0 - 2j), complex(2j, -0.0), complex(1j, 1))
