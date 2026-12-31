# Functions that only pass on their arguments are called directly, without this
# file, so prefer that form.

pi = 3.141592653589793
e = 2.718281828459045
tau = 6.283185307179586
inf = float("inf")
nan = float("nan")


def acos(x, /):
    return __math_acos(x)


def acosh(x, /):
    return __math_acosh(x)


def asin(x, /):
    return __math_asin(x)


def asinh(x, /):
    return __math_asinh(x)


def atan(x, /):
    return __math_atan(x)


def atan2(y, x, /):
    return __math_atan2(y, x)


def atanh(x, /):
    return __math_atanh(x)


def cbrt(x, /):
    return __math_cbrt(x)


def copysign(x, y, /):
    return __math_copysign(x, y)


def cos(x, /):
    return __math_cos(x)


def cosh(x, /):
    return __math_cosh(x)


def erf(x, /):
    return __math_erf(x)


def erfc(x, /):
    return __math_erfc(x)


def exp(x, /):
    return __math_exp(x)


def exp2(x, /):
    return __math_exp2(x)


def expm1(x, /):
    return __math_expm1(x)


def fabs(x, /):
    return __math_fabs(x)


def fma(x, y, z, /):
    return __math_fma(x, y, z)


def fmod(x, y, /):
    return __math_fmod(x, y)


def gamma(x, /):
    return __math_gamma(x)


def isqrt(n, /):
    return __math_isqrt(n)


def ldexp(x, i, /):
    return __math_ldexp(x, i)


def lgamma(x, /):
    return __math_lgamma(x)


def log10(x, /):
    return __math_log10(x)


def log1p(x, /):
    return __math_log1p(x)


def log2(x, /):
    return __math_log2(x)


def pow(x, y, /):
    return __math_pow(x, y)


def remainder(x, y, /):
    return __math_remainder(x, y)


def sin(x, /):
    return __math_sin(x)


def sinh(x, /):
    return __math_sinh(x)


def sqrt(x, /):
    return __math_sqrt(x)


def tan(x, /):
    return __math_tan(x)


def tanh(x, /):
    return __math_tanh(x)


def ulp(x, /):
    return __math_ulp(x)


def log(x, base=None, /):
    if base is None:
        return __math_log(x)
    return __math_log(x) / __math_log(base)


def degrees(x, /):
    return x * (180.0 / pi)


def radians(x, /):
    return x * (pi / 180.0)


def floor(x, /):
    if isinstance(x, int):
        return int(x)
    return __math_floor(x)


def ceil(x, /):
    if isinstance(x, int):
        return int(x)
    return __math_ceil(x)


def trunc(x, /):
    if isinstance(x, int):
        return int(x)
    return __math_trunc(x)


def modf(x, /):
    if isinf(x):
        return copysign(0.0, x), float(x)
    part = fmod(x, 1.0)
    return part, copysign(fabs(x) - fabs(part), x)


def frexp(x, /):
    return __math_mantissa(x), __math_exponent(x)


def nextafter(x, y, /, *, steps=None):
    if steps is None:
        return __math_next(x, y)
    return __math_next_steps(x, y, steps)


def isnan(x, /):
    return x != x


def isinf(x, /):
    return x == inf or x == -inf


def isfinite(x, /):
    return not (x != x or x == inf or x == -inf)


def isclose(a, b, *, rel_tol=1e-09, abs_tol=0.0):
    if rel_tol < 0.0 or abs_tol < 0.0:
        raise ValueError("tolerances must be non-negative")
    if a == b:
        return True
    if isinf(a) or isinf(b):
        return False
    difference = fabs(b - a)
    return difference <= fabs(rel_tol * b) or difference <= fabs(rel_tol * a) or difference <= abs_tol


def hypot(x=0.0, y=0.0, z=0.0, w=0.0, /, *more):
    # Up to four numbers need no loop. Zeros do not change the result.
    # float() would accept text. The checks only remain in code for text.
    if isinstance(x, str) or isinstance(y, str) or isinstance(z, str) or isinstance(w, str):
        raise TypeError("must be real number, not str")
    if isinstance(x, bytes) or isinstance(y, bytes) or isinstance(z, bytes) or isinstance(w, bytes):
        raise TypeError("must be real number, not bytes")
    first = [float(x), float(y), float(z), float(w)]
    if len(more) == 0:
        return __math_norm(first)
    return __math_norm(first + [__math_fabs(c) for c in more])


def dist(p, q, /):
    if len(p) != len(q):
        raise ValueError("both points must have the same number of dimensions")
    return __math_norm([float(a - b) for a, b in zip(p, q)])


def fsum(seq, /):
    return __math_fsum([float(x) for x in seq])


def sumprod(p, q, /):
    first = list(p)
    second = list(q)
    if len(first) != len(second):
        raise ValueError("Inputs are not the same length")
    plain = sum([a * b for a, b in zip(first, second)])
    if isinstance(plain, float):
        return _sumprod_floats(first, second)
    return plain


def _sumprod_floats(p, q):
    # As CPython: exact for integers at the start, precise for the floats after them,
    # and as usual from the first pair without a float on, or after large integers.
    total = 0
    xs = []
    ys = []
    step = 0
    for a, b in zip(p, q):
        floats = isinstance(a, float) or isinstance(b, float)
        if step == 0 and (floats or isinstance(a, bool) or isinstance(b, bool)):
            step = 1
        if step == 1 and not floats:
            step = 2
            if xs:
                total = __math_sumprod(float(total), xs, ys)
        if step == 1:
            xs.append(float(a))
            ys.append(float(b))
        else:
            total += a * b
            if step == 0 and (max(a, b, a * b, total) >= 2 ** 63 or min(a, b, a * b, total) < -2 ** 63):
                step = 2
    if step == 1:
        total = __math_sumprod(float(total), xs, ys)
    return float(total)


def prod(iterable, /, *, start=1):
    numbers = list(iterable)
    result = sum(numbers[:0]) + start
    for number in numbers:
        result *= number
    return result


def factorial(n, /):
    if n < 0:
        raise ValueError("factorial() not defined for negative values")
    result = 1
    for i in range(2, n + 1):
        result *= i
    return result


def gcd(*integers):
    result = 0
    for number in integers:
        a = abs(result)
        b = abs(number)
        while b:
            a, b = b, a % b
        result = a
    return result


def lcm(*integers):
    result = 1
    for number in integers:
        if number == 0:
            return 0
        result = abs(result // gcd(result, number) * number)
    return result


def comb(n, k, /):
    if n < 0:
        raise ValueError("n must be a non-negative integer")
    if k < 0:
        raise ValueError("k must be a non-negative integer")
    if k > n:
        return 0
    k = min(k, n - k)
    result = 1
    for i in range(1, k + 1):
        # Dividing first keeps the numbers small.
        factor = n - k + i
        shared = gcd(result, i)
        result = result // shared * (factor // (i // shared))
    return result


def perm(n, k=None, /):
    if k is None:
        count = n
    else:
        count = k
    if n < 0:
        raise ValueError("n must be a non-negative integer")
    if count < 0:
        raise ValueError("k must be a non-negative integer")
    if count > n:
        return 0
    result = 1
    for i in range(count):
        result *= n - i
    return result
