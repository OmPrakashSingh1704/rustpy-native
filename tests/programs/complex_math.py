# The module cmath.
import cmath
import math


def show(*values):
    # The last digits depend on the system.
    print(*[f"{complex(z).real:.12g} {complex(z).imag:.12g}" for z in values], sep="; ")


numbers = [1 + 2j, -1 + 0j, 0.5j, -3.25 - 4j, 0.001 + 0.002j, 30 - 7j, 1e200 + 1e200j, -0.7 + 0.7j, 2, 0.3, 1e-310 + 1e-310j]
functions = [
    cmath.sqrt, cmath.log, cmath.log10, cmath.asin, cmath.acos, cmath.atan, cmath.asinh, cmath.acosh, cmath.atanh,
]
for z in numbers:
    w = complex(z)
    for f in functions:
        try:
            show(f(w))
        except ValueError as error:
            print(error)
    show(cmath.phase(w), cmath.polar(w)[0], cmath.polar(w)[1])
for w in [1 + 2j, -1 + 0j, 0.5j, -3.25 - 4j, 30 - 7j, 0.001 + 0.002j, 709 + 1j, -800 + 1j]:
    try:
        show(cmath.exp(w), cmath.sinh(w), cmath.cosh(w), cmath.tanh(w))
        show(cmath.sin(w), cmath.cos(w), cmath.tan(w))
    except OverflowError as error:
        print(error)
show(cmath.sqrt(-1), cmath.exp(1j * cmath.pi), cmath.log(8, 2), cmath.log(100j, 10))
show(cmath.rect(2, math.pi / 3), cmath.rect(3, 0))
print(cmath.polar(-1))
print(cmath.isclose(1 + 1j, 1 + 1.0000000001j), cmath.isclose(1, 1.1), cmath.isclose(1, 1.1, abs_tol=0.2))
print(cmath.isnan(cmath.nanj), cmath.isinf(cmath.infj), cmath.isfinite(1j), cmath.inf, cmath.tau, cmath.e)
for bad in [0j]:
    try:
        print(cmath.log(bad))
    except ValueError as error:
        print(error)
