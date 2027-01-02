from fractions import Fraction
import random, math
F = Fraction
print(F(1, 2), repr(F(6, -4)), F("3/4"), F(" -1.25e-2 "), F(0.5), F(3), F(), F("1_000"), F(F(1, 2), 3), F("2E3"), F(".5"), F("7."))
a, b = F(1, 3), F(-5, 4)
print(a + b, a - b, a * b, a / b, a // b, a % b, a ** 2, b ** -3, -a, abs(b), +a, a + 1, 1 + a, 2 - a, 2 * a, 1 / a, a / 2, 3 // a, 3 % b)
print(a + 0.5, 0.5 + a, 1.5 - a, a * 2.0, 1.0 / a, a ** 0.5, float(a), int(b), round(F(5, 2)), round(F(7, 2)), round(F(22, 7), 2), round(F(1234), -2), math.floor(b), math.ceil(b), math.trunc(b))
print(a == F(2, 6), a == 0.5, F(1, 2) == 0.5, F(2) == 2, a < b, a < 1, a >= 0.1, 1 > a, a != b, bool(F(0)), sorted([a, b, F(1, 10)]), max(a, b), F(1, 2) < float("inf"), a == "x")
print(F(math.pi).limit_denominator(1000), F("3.1415926535897932").limit_denominator(10), F(1, 2).limit_denominator(1), a.numerator, a.denominator, a.as_integer_ratio(), F(4, 2).is_integer(), F.from_float(0.1))
print(hash(F(1, 2)) == hash(0.5), hash(F(7)) == hash(7), hash(F(-1, 3)), hash(a), {F(1, 2): "x"}[F(2, 4)], len({F(1, 2), F(2, 4)}), sum([F(1, 2), F(1, 3)], F(0)), f"{a} {a!r}")
for f in [lambda: F(1, 0), lambda: F("a"), lambda: F("1/0"), lambda: F("1__0"), lambda: F(""), lambda: a / 0, lambda: F(0) ** -1, lambda: F("1/2").limit_denominator(0), lambda: F("1 /2")]:
    try: print(f())
    except (ValueError, ZeroDivisionError) as e: print(type(e).__name__, e)
random.seed(6)
for _ in range(150):
    a = F(random.randrange(-99, 99), random.randrange(1, 60)); b = F(random.randrange(-10**9, 10**9), random.randrange(1, 10**6)) + 0
    if b == 0: continue
    print(a + b, a - b, a * b, a / b, a // b, a % b, a < b, a >= b, hash(b), round(b), round(b, 3), float(b), b.limit_denominator(random.randrange(1, 999)), a ** random.randrange(0, 5))
import random
from fractions import Fraction
random.seed(3)
good = 0
for _ in range(600):
    t = "".join([random.choice("11220_/ .eE+-") for _ in range(random.randrange(1, 8))])
    try:
        print(repr(t), Fraction(t))
        good += 1
    except (ValueError, ZeroDivisionError) as e: print(type(e).__name__, e)
print(good)
print(divmod(Fraction(7, 2), 1))
print(divmod(Fraction(-7, 2), Fraction(2, 3)))
print(divmod(Fraction(7, 2), 0.5))
