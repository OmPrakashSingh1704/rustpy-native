import math
import math as m

# Systems can differ in the last digits here.
for x in [-2.5, -0.5, 0.0, 0.3, 1.5, 4.0, 27.5, 150.5]:
    print(f"{m.erf(x):.12g} {m.erfc(x):.12g}", end=" ")
    if x != 0.0:
        print(f"{m.gamma(x):.12g} {m.lgamma(x):.12g}")
print(math.gamma(5), math.gamma(23), math.gamma(math.inf), math.lgamma(2), math.lgamma(-math.inf), math.erf(math.inf), math.erfc(-math.inf))
print(math.fma(0.1, 10, -1), math.fma(1e308, 10.0, -math.inf), math.fma(2, 3, 4), math.fma(math.nan, 1, 1))
print(math.remainder(7.5, 2), math.remainder(5, 2), math.remainder(-3, 2), math.remainder(-4, 2), math.remainder(1, math.inf), math.remainder(5e-324, 1e-323))
print(math.frexp(8.5), math.frexp(-0.3), math.frexp(0), math.frexp(5e-324), math.frexp(-math.inf), math.frexp(1.7976931348623157e308))
print(math.ldexp(0.5, 4), math.ldexp(1, -1074), math.ldexp(3, -1075), math.ldexp(1.5, -2000), math.ldexp(-1.0, -10**30), math.ldexp(0.0, 10**30), math.ldexp(0.5, 1024), math.ldexp(3, True))
print(math.nextafter(1, 2), math.nextafter(0, -1), math.nextafter(-0.0, 0.0), math.nextafter(5e-324, -0.0), math.nextafter(5e-324, -0.0, steps=1), math.nextafter(5, 5), math.nextafter(math.nan, 1), math.nextafter(1, 2, steps=0))
print(math.nextafter(1, 2, steps=3), math.nextafter(1.0, math.inf, steps=2**70), math.nextafter(-1.0, 1, steps=2**62), math.nextafter(-1e-323, 1, steps=5))
print(math.ulp(1), math.ulp(0), math.ulp(-1e10), math.ulp(1.7976931348623157e308), math.ulp(-math.inf), math.ulp(math.nan))
print(math.hypot(1, 2, 3, 4, 5), math.hypot(*[1.0, 2.0]), math.hypot(*range(9)), list(map(math.hypot, [3, 5], [4, 12])))
print(math.sumprod([1, 2], [3, 4]), math.sumprod([0.1] * 10, [0.1] * 10), math.sumprod(range(3), (1.5, 2.5, 3.5)), math.sumprod([10**20], [10**20]))
print(math.sumprod([], []), math.sumprod([True, False], [2, 3]), math.sumprod([1j, 2j], [2, 3]), math.sumprod((x for x in range(3)), {1, 2, 3}))
print(math.sumprod([1e308, 1e308, -1e308], [1, 1, 1]), math.sumprod([1e16, 1.0, -1e16], [1.0, 1.0, 1.0]), math.sumprod([-0.0], [1.0]))
# Where integers and floats meet, the order decides how precise the sum is.
ones = [1] * 7
print(math.sumprod([1, 0.1, 0.2, 0.3, 0.7], ones[:5]), math.sumprod([0.1, 0.2, 5, 0.3, 0.7], ones[:5]))
print(math.sumprod([True, 0.1, 0.2, 0.3], [True, 1, 1, 1]), math.sumprod([10**17, 1, 0.7, 0.1, 1e300, 1e300], [10**18, 1, 10**18, 1e10, -0.7, -7]))
print(math.sumprod([-2**62, 0.1, 0.2, 0.3], [2, 1, 1, 1]), math.sumprod([2**62, 0.1, 0.2, 0.3], [2, 1, 1, 1]))


def attempt(function, x):
    try:
        print(function(x))
    except ValueError as error:
        print("ValueError", error)
    except OverflowError as error:
        print("OverflowError", error)
    except TypeError as error:
        print("TypeError", error)


for x in [0.0, -3.0, -math.inf, 172.0, 1e-309, 1e308, -200.5]:
    attempt(math.gamma, x)
    attempt(lambda x: math.lgamma(x) > 0, x)
attempt(lambda x: math.fma(x, 0.0, 1.0), math.inf)
attempt(lambda x: math.fma(x, 10.0, 0.0), 1e308)
attempt(lambda x: math.remainder(x, 0.0), 1.0)
attempt(lambda x: math.remainder(x, 1.0), math.inf)
attempt(lambda x: math.ldexp(x, 1024), 1.0)
attempt(lambda x: math.ldexp(x, 10**30), 1.0)
attempt(lambda n: math.nextafter(1, 2, steps=n), -1)
attempt(lambda n: math.nextafter(1, 2, steps=n), -10**30)
attempt(lambda x: math.sumprod([x], [1, 2]), 1)
attempt(lambda x: math.sumprod([10**400], [x]), 1.5)
attempt(lambda x: math.hypot(x, 4), "3")
attempt(lambda x: math.hypot(3, x, 5), b"4")
