# The formulas of CPython, so that the last digits are the same too.

pi = 3.141592653589793
e = 2.718281828459045
tau = 6.283185307179586
inf = float("inf")
nan = float("nan")
infj = complex(0.0, inf)
nanj = complex(0.0, nan)

_LARGE = 1.7976931348623157e308 / 4
_SQRT_LARGE = 6.703903964971298e153
_LOG_LARGE = 708.3964185322641
_SMALL = 2.2250738585072014e-308
_SQRT_SMALL = 1.4916681462400413e-154
_LN2 = 0.6931471805599453
_LN10 = 2.302585092994046


def phase(z, /):
    z = complex(z)
    return __math_atan2(z.imag, z.real)


def polar(z, /):
    z = complex(z)
    return abs(z), __math_atan2(z.imag, z.real)


def rect(r, phi, /):
    r, phi = float(r), float(phi)
    if phi == 0.0:
        return complex(r, r * phi)
    return complex(r * __math_cos(phi), r * __math_sin(phi))


def exp(z, /):
    z = complex(z)
    if z.real > _LOG_LARGE:
        size = __math_exp(z.real - 1.0)
        real, imag = size * __math_cos(z.imag) * e, size * __math_sin(z.imag) * e
        if isinf(complex(real, imag)):
            raise OverflowError("math range error")
        return complex(real, imag)
    size = __math_exp(z.real)
    return complex(size * __math_cos(z.imag), size * __math_sin(z.imag))


def _log(z):
    x, y = abs(z.real), abs(z.imag)
    if x > _LARGE or y > _LARGE:
        size = __math_log(_hypot(x / 2.0, y / 2.0)) + _LN2
    elif x < _SMALL and y < _SMALL:
        if x == 0.0 and y == 0.0:
            raise ValueError("math domain error")
        size = __math_log(_hypot(x * 2.0 ** 53, y * 2.0 ** 53)) - 53.0 * _LN2
    else:
        h = _hypot(x, y)
        if 0.71 <= h <= 1.73:
            a, b = (x, y) if x > y else (y, x)
            size = __math_log1p((a - 1.0) * (a + 1.0) + b * b) / 2.0
        else:
            size = __math_log(h)
    return complex(size, __math_atan2(z.imag, z.real))


def _hypot(x, y):
    return abs(complex(x, y))


def log(z, base=None, /):
    result = _log(complex(z))
    if base is None:
        return result
    return result / _log(complex(base))


def log10(z, /):
    result = _log(complex(z))
    return complex(result.real / _LN10, result.imag / _LN10)


def sqrt(z, /):
    z = complex(z)
    if z.real == 0.0 and z.imag == 0.0:
        return complex(0.0, z.imag)
    x, y = abs(z.real), abs(z.imag)
    if x < _SMALL and y < _SMALL:
        x *= 2.0 ** 53
        s = __math_sqrt(x + _hypot(x, y * 2.0 ** 53)) * 2.0 ** -27
    else:
        x /= 8.0
        s = 2.0 * __math_sqrt(x + _hypot(x, y / 8.0))
    d = y / (2.0 * s)
    if z.real >= 0.0:
        return complex(s, __math_copysign(d, z.imag))
    return complex(d, __math_copysign(s, z.imag))


def acos(z, /):
    z = complex(z)
    x, y = z.real, z.imag
    if abs(x) > _LARGE or abs(y) > _LARGE:
        size = __math_log(_hypot(x / 2.0, y / 2.0)) + _LN2 * 2.0
        return complex(__math_atan2(abs(y), x), -__math_copysign(size, y))
    a, b = sqrt(complex(1.0 - x, -y)), sqrt(complex(1.0 + x, y))
    return complex(2.0 * __math_atan2(a.real, b.real), __math_asinh(b.real * a.imag - b.imag * a.real))


def acosh(z, /):
    z = complex(z)
    x, y = z.real, z.imag
    if abs(x) > _LARGE or abs(y) > _LARGE:
        return complex(__math_log(_hypot(x / 2.0, y / 2.0)) + _LN2 * 2.0, __math_atan2(y, x))
    a, b = sqrt(complex(x - 1.0, y)), sqrt(complex(x + 1.0, y))
    return complex(__math_asinh(a.real * b.real + a.imag * b.imag), 2.0 * __math_atan2(a.imag, b.real))


def asinh(z, /):
    z = complex(z)
    x, y = z.real, z.imag
    if abs(x) > _LARGE or abs(y) > _LARGE:
        size = __math_log(_hypot(x / 2.0, y / 2.0)) + _LN2 * 2.0
        return complex(__math_copysign(size, x), __math_atan2(y, abs(x)))
    a, b = sqrt(complex(1.0 + y, -x)), sqrt(complex(1.0 - y, x))
    return complex(__math_asinh(a.real * b.imag - b.real * a.imag), __math_atan2(y, a.real * b.real - a.imag * b.imag))


def asin(z, /):
    z = complex(z)
    s = asinh(complex(-z.imag, z.real))
    return complex(s.imag, -s.real)


def atanh(z, /):
    z = complex(z)
    x, y = z.real, z.imag
    if x < 0.0 or x == 0.0 and __math_copysign(1.0, x) < 0.0:
        return -_atanh(-x, -y)
    return _atanh(x, y)


def _atanh(x, y):
    size = abs(y)
    if x > _SQRT_LARGE or size > _SQRT_LARGE:
        h = _hypot(x / 2.0, size / 2.0)
        return complex(x / 4.0 / h / h, -__math_copysign(pi / 2.0, -y))
    if x == 1.0 and size < _SQRT_SMALL:
        if size == 0.0:
            raise ValueError("math domain error")
        real = -__math_log(__math_sqrt(size) / __math_sqrt(_hypot(size, 2.0)))
        return complex(real, __math_copysign(__math_atan2(2.0, -size) / 2.0, y))
    real = __math_log1p(4.0 * x / ((1.0 - x) * (1.0 - x) + size * size)) / 4.0
    return complex(real, -__math_atan2(-2.0 * y, (1.0 - x) * (1.0 + x) - size * size) / 2.0)


def atan(z, /):
    z = complex(z)
    s = atanh(complex(-z.imag, z.real))
    return complex(s.imag, -s.real)


def cosh(z, /):
    z = complex(z)
    x, y = z.real, z.imag
    if abs(x) > _LOG_LARGE:
        x -= __math_copysign(1.0, x)
        return _finite(__math_cos(y) * __math_cosh(x) * e, __math_sin(y) * __math_sinh(x) * e)
    return complex(__math_cos(y) * __math_cosh(x), __math_sin(y) * __math_sinh(x))


def sinh(z, /):
    z = complex(z)
    x, y = z.real, z.imag
    if abs(x) > _LOG_LARGE:
        x -= __math_copysign(1.0, x)
        return _finite(__math_cos(y) * __math_sinh(x) * e, __math_sin(y) * __math_cosh(x) * e)
    return complex(__math_cos(y) * __math_sinh(x), __math_sin(y) * __math_cosh(x))


def _finite(real, imag):
    if abs(real) == inf or abs(imag) == inf:
        raise OverflowError("math range error")
    return complex(real, imag)


def tanh(z, /):
    z = complex(z)
    x, y = z.real, z.imag
    if abs(x) > _LOG_LARGE:
        return complex(__math_copysign(1.0, x), 4.0 * __math_sin(y) * __math_cos(y) * __math_exp(-2.0 * abs(x)))
    a, b, c = __math_tanh(x), __math_tan(y), 1.0 / __math_cosh(x)
    product = a * b
    size = 1.0 + product * product
    return complex(a * (1.0 + b * b) / size, b / size * c * c)


def cos(z, /):
    z = complex(z)
    return cosh(complex(-z.imag, z.real))


def sin(z, /):
    z = complex(z)
    s = sinh(complex(-z.imag, z.real))
    return complex(s.imag, -s.real)


def tan(z, /):
    z = complex(z)
    s = tanh(complex(-z.imag, z.real))
    return complex(s.imag, -s.real)


def isnan(z, /):
    z = complex(z)
    return z.real != z.real or z.imag != z.imag


def isinf(z, /):
    z = complex(z)
    return abs(z.real) == inf or abs(z.imag) == inf


def isfinite(z, /):
    z = complex(z)
    return z.real - z.real == 0.0 and z.imag - z.imag == 0.0


def isclose(a, b, *, rel_tol=1e-09, abs_tol=0.0):
    if rel_tol < 0.0 or abs_tol < 0.0:
        raise ValueError("tolerances must be non-negative")
    a, b = complex(a), complex(b)
    if a == b:
        return True
    if isinf(a) or isinf(b):
        return False
    difference = abs(a - b)
    return difference <= rel_tol * abs(b) or difference <= rel_tol * abs(a) or difference <= abs_tol
