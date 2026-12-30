import math
import math as m
from math import floor, pi as PI, sqrt

print(math.pi, math.e, math.tau, math.inf, -math.inf, math.nan)
print(sqrt(2), sqrt(16), math.sqrt(True), PI)
for x in [0.1, 0.5, 0.9, 1.0]:
    print(m.sin(x), m.cos(x), m.tan(x), m.asin(x), m.acos(x), m.atan(x))
    print(m.sinh(x), m.cosh(x), m.tanh(x), m.asinh(x), m.acosh(x + 1), m.atanh(x / 2))
    print(m.exp(x), m.expm1(x), m.exp2(x), m.log(x), m.log1p(x), m.log2(x), m.log10(x), m.cbrt(x))
print(math.log(8, 2), math.log(100, 10), math.log(10), math.log10(1000), math.log2(1024))
print(math.atan2(1, -1), math.atan2(0, -1), math.pow(2, 10), math.pow(2, 0.5), math.copysign(3, -0.0))
print(floor(2.7), floor(-2.7), floor(5), math.ceil(2.1), math.ceil(-2.1), math.trunc(-2.9), math.ceil(True))
print(math.fabs(-3), math.fmod(-7, 3), math.modf(3.25), math.modf(-2.5), math.modf(math.inf))
print(math.degrees(math.pi), math.radians(180), math.degrees(1), math.radians(45))
print(math.isnan(math.nan), math.isinf(-math.inf), math.isfinite(1.5), math.isnan(1), math.isfinite(math.nan))
print(math.isclose(0.1 + 0.2, 0.3), math.isclose(1, 1.1), math.isclose(1, 1.1, abs_tol=0.2), math.isclose(5, 5.1, rel_tol=0.1))
print(math.hypot(3, 4), math.hypot(1, 1), math.hypot(1.5, 2.5, 3.5), math.hypot(), math.hypot(1e200, 1e200), math.hypot(-2))
print(math.hypot(0.1, 0.2), math.hypot(1e-320, 0), math.dist([1, 2], [4, 6]), math.dist((1.5, 2.0, 3.0), (0.0, 0.5, 0.25)))
print(math.fsum([0.1] * 10), sum([0.1] * 9), math.fsum([1e100, 1.0, -1e100]), math.fsum([1, 2]), math.fsum([1e16, 1.0, 1e-16]))
print(math.prod([1, 2, 3, 4]), math.prod([1.5, 2.0]), math.prod([2, 3], start=5), math.prod(range(1, 6)))
print(math.factorial(0), math.factorial(5), math.factorial(20))
print(math.gcd(12, 18), math.gcd(), math.gcd(-4), math.gcd(12, 18, 27), math.gcd(0, 5), math.lcm(4, 6), math.lcm(), math.lcm(3, 0))
print(math.comb(5, 2), math.comb(60, 30), math.comb(3, 5), math.perm(5, 2), math.perm(5), math.perm(3, 4))
print(math.isqrt(17), math.isqrt(10**18 - 1), math.isqrt(0))

table = {"sin": math.sin, "cos": math.cos}
for name, function in table.items():
    print(name, function(0.5))
print(list(map(math.sqrt, [1.0, 4.0, 9.0])), sorted([3, -1, 2], key=math.fabs))


def attempt(function, x):
    try:
        print(function(x))
    except ValueError as error:
        print("ValueError", error)
    except OverflowError as error:
        print("OverflowError", error)


attempt(math.sqrt, -1.0)
attempt(math.log, 0.0)
attempt(math.exp, 1000.0)
attempt(math.acos, 2.0)
attempt(math.sin, math.inf)
attempt(math.cosh, 1000.0)
attempt(math.atanh, 1.0)
attempt(lambda x: math.pow(0.0, x), -1.0)
attempt(lambda x: math.pow(10.0, x), 400.0)
attempt(lambda x: math.fmod(x, 0.0), 1.0)
attempt(math.isqrt, -1)
attempt(math.factorial, -1)
