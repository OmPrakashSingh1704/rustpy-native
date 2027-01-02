# Written from the General Decimal Arithmetic Specification and the documentation
# of Python.

from math import isqrt as _isqrt
from typing import NamedTuple

ROUND_CEILING = "ROUND_CEILING"
ROUND_FLOOR = "ROUND_FLOOR"
ROUND_UP = "ROUND_UP"
ROUND_DOWN = "ROUND_DOWN"
ROUND_HALF_UP = "ROUND_HALF_UP"
ROUND_HALF_DOWN = "ROUND_HALF_DOWN"
ROUND_HALF_EVEN = "ROUND_HALF_EVEN"
ROUND_05UP = "ROUND_05UP"

_ROUNDINGS = (ROUND_CEILING, ROUND_FLOOR, ROUND_UP, ROUND_DOWN, ROUND_HALF_UP, ROUND_HALF_DOWN, ROUND_HALF_EVEN, ROUND_05UP)

MAX_PREC = 999999999999999999
MAX_EMAX = 999999999999999999
MIN_EMIN = -999999999999999999
MIN_ETINY = -1999999999999999997
HAVE_THREADS = True
HAVE_CONTEXTVAR = True


class DecimalException(ArithmeticError):
    def __repr__(self):
        text = str(self)
        # Python keeps a list of classes as the argument.
        if not text.startswith("[<class"):
            text = repr(text) if text else ""
        return f"{type(self).__name__}({text})"


class Clamped(DecimalException):
    pass


class InvalidOperation(DecimalException):
    pass


class ConversionSyntax(InvalidOperation):
    pass


class DivisionImpossible(InvalidOperation):
    pass


class DivisionUndefined(InvalidOperation):
    pass


class InvalidContext(InvalidOperation):
    pass


class DivisionByZero(DecimalException, ZeroDivisionError):
    pass


class Inexact(DecimalException):
    pass


class Rounded(DecimalException):
    pass


class Subnormal(DecimalException):
    pass


class Overflow(Inexact, Rounded):
    pass


class Underflow(Inexact, Rounded, Subnormal):
    pass


class FloatOperation(DecimalException, TypeError):
    pass


# The signals as bits, in the order in which the flags show them
_INVALID = 1
_FLOAT = 2
_ZERO = 4
_OVERFLOW = 8
_UNDERFLOW = 16
_SUBNORMAL = 32
_INEXACT = 64
_ROUNDED = 128
_CLAMPED = 256

_NAMES = ("InvalidOperation", "FloatOperation", "DivisionByZero", "Overflow", "Underflow", "Subnormal", "Inexact",
          "Rounded", "Clamped")


def _bit(signal):
    name = signal.__name__
    for i in range(9):
        if _NAMES[i] == name:
            return 1 << i
    raise KeyError("invalid error flag")


def _bits(signals):
    if signals is None:
        return 0
    found = 0
    for signal in signals:
        found |= _bit(signal)
    return found


def _shown(bits):
    # A context has them in another order than its flags.
    return "[" + ", ".join([_NAMES[i] for i in (8, 0, 2, 6, 1, 3, 7, 5, 4) if bits >> i & 1]) + "]"


# The flags or traps of a context, which look like a dict with the signals as keys
class SignalDict:
    def __init__(self, context, traps):
        self._context = context
        self._traps = traps

    def _bits(self):
        return self._context._traps if self._traps else self._context._flags

    def __getitem__(self, signal):
        return self._bits() & _bit(signal) != 0

    def __setitem__(self, signal, value):
        bits = self._bits() & ~_bit(signal)
        if value:
            bits |= _bit(signal)
        if self._traps:
            self._context._traps = bits
        else:
            self._context._flags = bits

    def __len__(self):
        return 9

    def __eq__(self, other):
        return self._bits() == other._bits()

    def __repr__(self):
        bits = self._bits()
        return "{" + ", ".join([f"<class 'decimal.{_NAMES[i]}'>:{bits >> i & 1 == 1}" for i in range(9)]) + "}"


class Context:
    def __init__(self, prec=None, rounding=None, Emin=None, Emax=None, capitals=None, clamp=None, flags=None, traps=None):
        self._prec = 28
        self._rounding = ROUND_HALF_EVEN
        self._emin = -999999
        self._emax = 999999
        self._capitals = 1
        self._clamp = 0
        self._flags = 0
        self._traps = _INVALID | _ZERO | _OVERFLOW
        if prec is not None:
            self.prec = prec
        if rounding is not None:
            self.rounding = rounding
        if Emin is not None:
            self.Emin = Emin
        if Emax is not None:
            self.Emax = Emax
        if capitals is not None:
            self.capitals = capitals
        if clamp is not None:
            self.clamp = clamp
        if flags is not None:
            self._flags = _bits(flags)
        if traps is not None:
            self._traps = _bits(traps)

    @property
    def prec(self):
        return self._prec

    @prec.setter
    def prec(self, value):
        if not 1 <= value <= MAX_PREC:
            raise ValueError("valid range for prec is [1, MAX_PREC]")
        self._prec = value

    @property
    def rounding(self):
        return self._rounding

    @rounding.setter
    def rounding(self, value):
        if value not in _ROUNDINGS:
            raise TypeError("valid values for rounding are:\n  [ROUND_CEILING, ROUND_FLOOR, ROUND_UP, ROUND_DOWN,\n"
                            "   ROUND_HALF_UP, ROUND_HALF_DOWN, ROUND_HALF_EVEN,\n   ROUND_05UP]")
        self._rounding = value

    @property
    def Emin(self):
        return self._emin

    @Emin.setter
    def Emin(self, value):
        if not MIN_EMIN <= value <= 0:
            raise ValueError("valid range for Emin is [MIN_EMIN, 0]")
        self._emin = value

    @property
    def Emax(self):
        return self._emax

    @Emax.setter
    def Emax(self, value):
        if not 0 <= value <= MAX_EMAX:
            raise ValueError("valid range for Emax is [0, MAX_EMAX]")
        self._emax = value

    @property
    def capitals(self):
        return self._capitals

    @capitals.setter
    def capitals(self, value):
        if value not in (0, 1):
            raise ValueError("valid values for capitals are 0 or 1")
        self._capitals = value

    @property
    def clamp(self):
        return self._clamp

    @clamp.setter
    def clamp(self, value):
        if value not in (0, 1):
            raise ValueError("valid values for clamp are 0 or 1")
        self._clamp = value

    @property
    def flags(self):
        return SignalDict(self, False)

    @property
    def traps(self):
        return SignalDict(self, True)

    def clear_flags(self):
        self._flags = 0

    def clear_traps(self):
        self._traps = 0

    def copy(self):
        new = Context(self._prec, self._rounding, self._emin, self._emax, self._capitals, self._clamp)
        new._flags = self._flags
        new._traps = self._traps
        return new

    def Etiny(self):
        return self._emin - self._prec + 1

    def Etop(self):
        return self._emax - self._prec + 1

    def __repr__(self):
        return (f"Context(prec={self._prec}, rounding={self._rounding}, Emin={self._emin}, Emax={self._emax}, "
                f"capitals={self._capitals}, clamp={self._clamp}, flags={_shown(self._flags)}, traps={_shown(self._traps)})")

    # Notes signals, and raises an error if one of them is trapped.
    def _signal(self, bits, name=""):
        self._flags |= bits
        trapped = bits & self._traps
        if not trapped:
            return
        shown = ", ".join([f"<class 'decimal.{_NAMES[i]}'>" for i in range(9) if trapped >> i & 1])
        text = f"[<class 'decimal.{name}'>]" if name and trapped & _INVALID else f"[{shown}]"
        if trapped & _INVALID:
            raise InvalidOperation(text)
        if trapped & _ZERO:
            raise DivisionByZero(text)
        if trapped & _OVERFLOW:
            raise Overflow(text)
        if trapped & _UNDERFLOW:
            raise Underflow(text)
        if trapped & _SUBNORMAL:
            raise Subnormal(text)
        if trapped & _INEXACT:
            raise Inexact(text)
        if trapped & _ROUNDED:
            raise Rounded(text)
        if trapped & _FLOAT:
            raise FloatOperation(text)
        raise Clamped(text)

    def _invalid(self, name="InvalidOperation"):
        self._signal(_INVALID, name)
        return _special(0, 2)

    def create_decimal(self, num="0", /):
        return self._created(Decimal(num, self))

    def _created(self, found):
        if found._kind > 1 and len(str(found._int)) > self._prec:
            return self._invalid("ConversionSyntax")
        return _fixed(found._sign, found._int, found._exp, self) if found._kind == 0 else found

    def create_decimal_from_float(self, f, /):
        return self._created(Decimal.from_float(f))

    def plus(self, x, /):
        return _decimal(x)._plus(0, self)

    def minus(self, x, /):
        return _decimal(x)._plus(1, self)

    def abs(self, x, /):
        x = _decimal(x)
        return x._plus(x._sign, self)

    def add(self, x, y, /):
        return _add(_decimal(x), _decimal(y), 0, self)

    def subtract(self, x, y, /):
        return _add(_decimal(x), _decimal(y), 1, self)

    def multiply(self, x, y, /):
        return _multiply(_decimal(x), _decimal(y), self)

    def divide(self, x, y, /):
        return _divide(_decimal(x), _decimal(y), self)

    def divide_int(self, x, y, /):
        return _divide_int(_decimal(x), _decimal(y), self)

    def remainder(self, x, y, /):
        return _remainder(_decimal(x), _decimal(y), self)

    def divmod(self, x, y, /):
        return _divmod(_decimal(x), _decimal(y), self)

    def remainder_near(self, x, y, /):
        return _decimal(x).remainder_near(y, self)

    def power(self, a, b, modulo=None):
        if modulo is not None:
            return _power_modulo(_decimal(a), _decimal(b), _decimal(modulo), self)
        return _power(_decimal(a), _decimal(b), self)

    def compare(self, x, y, /):
        return _decimal(x).compare(y, self)

    def compare_signal(self, x, y, /):
        return _decimal(x).compare_signal(y, self)

    def compare_total(self, x, y, /):
        return _decimal(x).compare_total(y)

    def compare_total_mag(self, x, y, /):
        return _decimal(x).compare_total_mag(y)

    def sqrt(self, x, /):
        return _decimal(x).sqrt(self)

    def exp(self, x, /):
        return _decimal(x).exp(self)

    def ln(self, x, /):
        return _decimal(x).ln(self)

    def log10(self, x, /):
        return _decimal(x).log10(self)

    def logb(self, x, /):
        return _decimal(x).logb(self)

    def fma(self, x, y, z, /):
        return _decimal(x).fma(y, z, self)

    def quantize(self, x, y, /):
        return _decimal(x).quantize(y, None, self)

    def normalize(self, x, /):
        return _decimal(x).normalize(self)

    def scaleb(self, x, y, /):
        return _decimal(x).scaleb(y, self)

    def shift(self, x, y, /):
        return _decimal(x).shift(y, self)

    def rotate(self, x, y, /):
        return _decimal(x).rotate(y, self)

    def max(self, x, y, /):
        return _decimal(x).max(y, self)

    def max_mag(self, x, y, /):
        return _decimal(x).max_mag(y, self)

    def min(self, x, y, /):
        return _decimal(x).min(y, self)

    def min_mag(self, x, y, /):
        return _decimal(x).min_mag(y, self)

    def next_minus(self, x, /):
        return _decimal(x).next_minus(self)

    def next_plus(self, x, /):
        return _decimal(x).next_plus(self)

    def next_toward(self, x, y, /):
        return _decimal(x).next_toward(y, self)

    def number_class(self, x, /):
        return _decimal(x).number_class(self)

    def same_quantum(self, x, y, /):
        return _decimal(x).same_quantum(y)

    def to_integral_value(self, x, /):
        return _decimal(x).to_integral_value(None, self)

    def to_integral_exact(self, x, /):
        return _decimal(x).to_integral_exact(None, self)

    def to_sci_string(self, x, /):
        return _decimal(x)._text(False, self)

    def to_eng_string(self, x, /):
        return _decimal(x)._text(True, self)

    def copy_abs(self, x, /):
        return _decimal(x).copy_abs()

    def copy_negate(self, x, /):
        return _decimal(x).copy_negate()

    def copy_sign(self, x, y, /):
        return _decimal(x).copy_sign(y)

    def copy_decimal(self, x, /):
        return _decimal(x)

    def canonical(self, x, /):
        return x

    def is_nan(self, x, /):
        return _decimal(x).is_nan()

    def is_zero(self, x, /):
        return _decimal(x).is_zero()

    def is_finite(self, x, /):
        return _decimal(x).is_finite()

    def is_infinite(self, x, /):
        return _decimal(x).is_infinite()

    def is_signed(self, x, /):
        return _decimal(x).is_signed()

    def is_normal(self, x, /):
        return _decimal(x).is_normal(self)

    def is_subnormal(self, x, /):
        return _decimal(x).is_subnormal(self)

    def is_qnan(self, x, /):
        return _decimal(x).is_qnan()

    def is_snan(self, x, /):
        return _decimal(x).is_snan()

    def radix(self):
        return _new(0, 10, 0)


def _make(prec, rounding, traps):
    new = Context(prec, rounding)
    new._traps = traps
    return new


DefaultContext = _make(28, ROUND_HALF_EVEN, _INVALID | _ZERO | _OVERFLOW)
BasicContext = _make(9, ROUND_HALF_UP, _INVALID | _ZERO | _OVERFLOW | _UNDERFLOW | _CLAMPED)
ExtendedContext = _make(9, ROUND_HALF_EVEN, 0)


class _Current:
    def __init__(self):
        self.context = DefaultContext.copy()


_current = _Current()


def getcontext():
    return _current.context


def setcontext(context, /):
    # These three stay as they are.
    if context is DefaultContext or context is BasicContext or context is ExtendedContext:
        context = context.copy()
        context.clear_flags()
    _current.context = context


class _Local:
    def __init__(self, context):
        self._new = context
        self._old = context

    def __enter__(self):
        self._old = getcontext()
        setcontext(self._new)
        return self._new

    def __exit__(self, kind, error, trace):
        setcontext(self._old)


def localcontext(ctx=None, *, prec=None, rounding=None, Emin=None, Emax=None, capitals=None, clamp=None, flags=None,
                 traps=None):
    new = getcontext().copy() if ctx is None else ctx.copy()
    if prec is not None:
        new.prec = prec
    if rounding is not None:
        new.rounding = rounding
    if Emin is not None:
        new.Emin = Emin
    if Emax is not None:
        new.Emax = Emax
    if capitals is not None:
        new.capitals = capitals
    if clamp is not None:
        new.clamp = clamp
    if flags is not None:
        new._flags = _bits(flags)
    if traps is not None:
        new._traps = _bits(traps)
    return _Local(new)


def _size(number):
    # The number of decimal digits
    if number < 1000000000000000:
        size = 1
        while number >= 1000:
            number //= 1000
            size += 3
        return size + 2 if number >= 100 else size + 1 if number >= 10 else size
    guess = (number.bit_length() - 1) * 30103 // 100000
    # That is at most one too small, or for huge numbers a bit more.
    power = 10 ** guess
    while power <= number:
        power *= 10
        guess += 1
    while guess > 1 and power // 10 > number:
        power //= 10
        guess -= 1
    return guess


def _rounds_up(rounding, sign, quotient, twice, divisor):
    # Whether quotient + twice / divisor / 2 becomes quotient + 1. The rest is not 0.
    if rounding == ROUND_HALF_EVEN:
        return twice > divisor or twice == divisor and quotient % 2 == 1
    if rounding == ROUND_HALF_UP:
        return twice >= divisor
    if rounding == ROUND_DOWN:
        return False
    if rounding == ROUND_UP:
        return True
    if rounding == ROUND_HALF_DOWN:
        return twice > divisor
    if rounding == ROUND_CEILING:
        return sign == 0
    if rounding == ROUND_FLOOR:
        return sign == 1
    return quotient % 5 == 0


def _shorter(sign, number, places, rounding):
    # number / 10 ** places, and whether that is exact
    divisor = 10 ** places
    quotient, rest = divmod(number, divisor)
    if rest and _rounds_up(rounding, sign, quotient, 2 * rest, divisor):
        quotient += 1
    return quotient, rest == 0


def _fixed(sign, number, exponent, context):
    # Makes a number fit the context, with the signals for that.
    prec = context._prec
    etiny = context._emin - prec + 1
    if number == 0:
        most = context._emax - prec + 1 if context._clamp else context._emax
        fitting = min(max(exponent, etiny), most)
        if fitting != exponent:
            context._signal(_CLAMPED)
        return _new(sign, 0, fitting)
    if number < 1000000000000000 and prec > 14 and -100 < exponent < 100 and context._emax > 200 and context._emin < -200:
        if not context._clamp:
            return _new(sign, number, exponent)
    size = _size(number)
    adjusted = exponent + size - 1
    if adjusted > context._emax:
        return _overflow(sign, context)
    target = exponent + size - prec
    if target < etiny:
        target = etiny
    signals = 0
    subnormal = adjusted < context._emin
    if exponent < target:
        if target - exponent > size:
            # Less than a tenth of the last place
            number = 1 if _rounds_up(context._rounding, sign, 0, 1, 10) else 0
            exact = False
        else:
            number, exact = _shorter(sign, number, target - exponent, context._rounding)
        exponent = target
        if number == 10 ** prec:
            number //= 10
            exponent += 1
            if exponent + prec - 1 > context._emax:
                return _overflow(sign, context)
        signals |= _ROUNDED
        if not exact:
            signals |= _INEXACT
            if subnormal:
                signals |= _UNDERFLOW
        if subnormal and number == 0:
            signals |= _CLAMPED
    if subnormal:
        signals |= _SUBNORMAL
    if context._clamp and exponent > context._emax - prec + 1:
        places = exponent - (context._emax - prec + 1)
        number *= 10 ** places
        exponent -= places
        signals |= _CLAMPED
    if signals:
        context._signal(signals)
    return _new(sign, number, exponent)


def _overflow(sign, context):
    context._signal(_OVERFLOW | _INEXACT | _ROUNDED)
    rounding = context._rounding
    if (rounding in (ROUND_DOWN, ROUND_05UP) or rounding == ROUND_CEILING and sign == 1
            or rounding == ROUND_FLOOR and sign == 0):
        return _new(sign, 10 ** context._prec - 1, context._emax - context._prec + 1)
    return _special(sign, 1)


class DecimalTuple(NamedTuple):
    sign: int
    digits: tuple[int, ...]
    exponent: int | str


def _plain_digits(text):
    return text != "" and text.isdecimal()


def _parse(text):
    # The sign, the number, the exponent and the kind; the kind is -1 for something else.
    digits = text.replace(".", "", 1)
    if digits.isdecimal():
        point = text.find(".")
        return 0, int(digits), 0 if point < 0 else point - len(digits), 0
    text = text.strip().replace("_", "")
    sign = 0
    if text[:1] in ("+", "-") and text:
        sign = 1 if text[0] == "-" else 0
        text = text[1:]
    lower = text.lower()
    if lower == "inf" or lower == "infinity":
        return sign, 0, 0, 1
    for start, kind in (("nan", 2), ("snan", 3)):
        if lower.startswith(start):
            rest = lower[len(start):]
            if rest == "":
                return sign, 0, 0, kind
            if rest.isdecimal():
                return sign, int(rest), 0, kind
            return 0, 0, 0, -1
    digits, mark, power = lower.partition("e")
    whole, _, part = digits.partition(".")
    if not (_plain_digits(whole) or whole == "") or not (_plain_digits(part) or part == "") or whole + part == "":
        return 0, 0, 0, -1
    exponent = -len(part)
    if mark:
        size = power[1:] if power[:1] in ("+", "-") and power else power
        if not _plain_digits(size):
            return 0, 0, 0, -1
        # More digits than any context allows
        number = int(size) if len(size.lstrip("0")) < 25 else 10 ** 25
        exponent += -number if power[0] == "-" else number
    return sign, int(whole + part), exponent, 0


_TENS = [10 ** i for i in range(19)]


def _ten(power):
    return _TENS[power] if power < 19 else 10 ** power


def _new(sign, number, exponent):
    return Decimal(number, _sign=sign, _exp=exponent)


def _special(sign, kind):
    found = _new(sign, 0, 0)
    found._kind = kind
    return found


# An operand that can be an integer
def _decimal(x):
    if isinstance(x, Decimal):
        return x
    if isinstance(x, int):
        return _new(1 if x < 0 else 0, abs(int(x)), 0)
    raise TypeError(f"conversion from {type(x).__name__} to Decimal is not supported")


def _nan(a, b, context):
    # The result if one of them is not a number
    for x in (a, b):
        if x._kind == 3:
            context._signal(_INVALID)
            return x._quiet(context)
    return a._quiet(context) if a._kind == 2 else b._quiet(context)


_MOST = 1000000000000000


def _is_usual(context):
    # Whether numbers below _MOST with an exponent from -99 to 99 always fit
    return context._prec > 14 and context._emax > 200 and context._emin < -200 and not context._clamp


def _add(a, b, negative, context):
    # Usual numbers need none of what follows.
    if a._kind == 0 and b._kind == 0:
        total = __decimal_sum(a._int, a._exp, b._int, b._exp, a._sign != b._sign ^ negative)
        if total != 0 and _is_usual(context):
            exponent = a._exp if a._exp < b._exp else b._exp
            if total < 0:
                return Decimal(-total, _sign=1 - a._sign, _exp=exponent)
            return Decimal(total, _sign=a._sign, _exp=exponent)
    if a._kind or b._kind:
        if a._kind > 1 or b._kind > 1:
            return _nan(a, b, context)
        other = b._sign ^ negative
        if a._kind:
            if b._kind and a._sign != other:
                return context._invalid()
            return a
        return _special(other, 1)
    sign = b._sign ^ negative
    exponent = min(a._exp, b._exp)
    if not a._int or not b._int:
        if not a._int and not b._int:
            if a._sign == sign:
                result = sign
            else:
                result = 1 if context._rounding == ROUND_FLOOR else 0
            return _fixed(result, 0, exponent, context)
        number, its, at = (b._int, sign, b._exp) if not a._int else (a._int, a._sign, a._exp)
        # As many zeros as fit
        places = min(at - exponent, max(context._prec - _size(number), 0)) if at > exponent else 0
        found = _fixed(its, number * 10 ** places, at - places, context)
        if at - places > exponent and not context._flags & _ROUNDED:
            context._signal(_ROUNDED)
        return found
    first, second = a._int, b._int
    gap = a._exp - b._exp
    if gap:
        # The smaller one only matters for the rounding if it is far below the other.
        if -20 < gap < 20:
            if gap > 0:
                first *= _ten(gap)
            else:
                second *= _ten(-gap)
        elif gap > 0:
            if a._exp + _size(first) - context._prec - 3 > b._exp + _size(second):
                places = _size(second) + context._prec + 4 + max(0, 0)
                shift = max(context._prec + 3 - _size(first), 0) + 1
                first *= 10 ** shift
                exponent = a._exp - shift
                second = 1
            else:
                first *= 10 ** gap
        else:
            if b._exp + _size(second) - context._prec - 3 > a._exp + _size(first):
                shift = max(context._prec + 3 - _size(second), 0) + 1
                second *= 10 ** shift
                exponent = b._exp - shift
                first = 1
            else:
                second *= _ten(-gap)
    total = (-first if a._sign else first) + (-second if sign else second)
    if total == 0:
        result = a._sign if a._sign == sign else 1 if context._rounding == ROUND_FLOOR else 0
        return _fixed(result, 0, exponent, context)
    return _fixed(1 if total < 0 else 0, abs(total), exponent, context)


def _multiply(a, b, context):
    sign = a._sign ^ b._sign
    if a._kind + b._kind == 0:
        number = a._int * b._int
        exponent = a._exp + b._exp
        if 0 < number < _MOST and -100 < exponent < 100 and _is_usual(context):
            return Decimal(number, _sign=sign, _exp=exponent)
        return _fixed(sign, number, exponent, context)
    if a._kind or b._kind:
        if a._kind > 1 or b._kind > 1:
            return _nan(a, b, context)
        if a._kind == 0 and a._int == 0 or b._kind == 0 and b._int == 0:
            return context._invalid()
        return _special(sign, 1)
    return _fixed(sign, a._int * b._int, a._exp + b._exp, context)


def _divide(a, b, context):
    sign = a._sign ^ b._sign
    if a._kind or b._kind:
        if a._kind > 1 or b._kind > 1:
            return _nan(a, b, context)
        if a._kind and b._kind:
            return context._invalid()
        if a._kind:
            return _special(sign, 1)
        context._signal(_CLAMPED)
        return _new(sign, 0, context.Etiny())
    if b._int == 0:
        if a._int == 0:
            return context._invalid("DivisionUndefined")
        context._signal(_ZERO)
        return _special(sign, 1)
    if a._int == 0:
        return _fixed(sign, 0, a._exp - b._exp, context)
    shift = max(_size(b._int) - _size(a._int) + context._prec + 1, 0)
    ideal = a._exp - b._exp
    exponent = ideal - shift
    quotient, rest = divmod(a._int * 10 ** shift, b._int)
    if rest:
        # So that rounding cannot take this for an exact result
        if quotient % 5 == 0:
            quotient += 1
    else:
        quotient, exponent = _stripped(quotient, exponent, ideal)
    return _fixed(sign, quotient, exponent, context)


def _stripped(number, exponent, most):
    # Without zeros at the end, as long as the exponent is not greater than `most`
    while exponent < most and number % 10 == 0:
        if exponent + 16 <= most and number % 10000000000000000 == 0:
            number //= 10000000000000000
            exponent += 16
        else:
            number //= 10
            exponent += 1
    return number, exponent


def _whole_parts(a, b, context):
    # The integer part of a / b, and the rest with its exponent; -1 if it has too many
    # digits
    exponent = min(a._exp, b._exp)
    if a._int == 0:
        return 0, 0, exponent
    if a._exp + _size(a._int) - b._exp - _size(b._int) > context._prec:
        return -1, 0, exponent
    if a._exp + _size(a._int) < b._exp + _size(b._int) - 1:
        return 0, a._int * 10 ** (a._exp - exponent), exponent
    quotient, rest = divmod(a._int * 10 ** (a._exp - exponent), b._int * 10 ** (b._exp - exponent))
    if quotient >= 10 ** context._prec:
        return -1, 0, exponent
    return quotient, rest, exponent


def _divide_int(a, b, context):
    sign = a._sign ^ b._sign
    if a._kind or b._kind:
        if a._kind > 1 or b._kind > 1:
            return _nan(a, b, context)
        if a._kind and b._kind:
            return context._invalid()
        return _special(sign, 1) if a._kind else _new(sign, 0, 0)
    if b._int == 0:
        if a._int == 0:
            return context._invalid("DivisionUndefined")
        context._signal(_ZERO)
        return _special(sign, 1)
    quotient, _, _ = _whole_parts(a, b, context)
    if quotient < 0:
        return context._invalid("DivisionImpossible")
    return _new(sign, quotient, 0)


def _remainder(a, b, context):
    if a._kind or b._kind:
        if a._kind > 1 or b._kind > 1:
            return _nan(a, b, context)
        if a._kind:
            return context._invalid()
        return _fixed(a._sign, a._int, a._exp, context)
    if b._int == 0:
        return context._invalid("InvalidOperation" if a._int else "DivisionUndefined")
    quotient, rest, exponent = _whole_parts(a, b, context)
    if quotient < 0:
        return context._invalid("DivisionImpossible")
    return _fixed(a._sign, rest, exponent, context)


def _divmod(a, b, context):
    if a._kind > 1 or b._kind > 1:
        found = _nan(a, b, context)
        return found, found
    if b._kind == 0 and b._int == 0 and a._kind == 0:
        if a._int == 0:
            found = context._invalid("DivisionUndefined")
            return found, found
        context._signal(_INVALID | _ZERO)
        return _special(a._sign ^ b._sign, 1), _special(0, 2)
    if a._kind:
        rest = context._invalid()
        return rest if b._kind else _special(a._sign ^ b._sign, 1), rest
    return _divide_int(a, b, context), _remainder(a, b, context)


def _compared(a, b):
    # -1, 0 or 1 for two that are numbers
    if a._kind or b._kind:
        first = 0 if a._kind == 0 else -1 if a._sign else 1
        second = 0 if b._kind == 0 else -1 if b._sign else 1
        return (first > second) - (first < second)
    if a._int == 0 or b._int == 0:
        if a._int == 0 and b._int == 0:
            return 0
        if a._int == 0:
            return 1 if b._sign else -1
        return -1 if a._sign else 1
    if a._sign != b._sign:
        return -1 if a._sign else 1
    bigger = -1 if a._sign else 1
    first, second = a._exp + _size(a._int), b._exp + _size(b._int)
    if first != second:
        return bigger if first > second else -bigger
    exponent = min(a._exp, b._exp)
    x, y = a._int * 10 ** (a._exp - exponent), b._int * 10 ** (b._exp - exponent)
    return 0 if x == y else bigger if x > y else -bigger


# ---- Logarithms and powers ----

# These work with integers that stand for number / 10 ** places.


class _Constants:
    def __init__(self):
        self.places = -1
        self.two = 0
        self.ten = 0


_constants = _Constants()


def _inverse_tangent(n, unit):
    # atanh(1 / n)
    total = 0
    power = unit // n
    square = n * n
    k = 1
    while power:
        total += power // k
        power //= square
        k += 2
    return total


def _logarithms(places):
    # ln(2) and ln(10)
    if _constants.places != places:
        unit = 10 ** (places + 10)
        a, b, c = _inverse_tangent(26, unit), _inverse_tangent(4801, unit), _inverse_tangent(8749, unit)
        _constants.two = (18 * a - 2 * b + 8 * c) // 10000000000
        a, b, c = _inverse_tangent(31, unit), _inverse_tangent(49, unit), _inverse_tangent(161, unit)
        _constants.ten = (46 * a + 34 * b + 20 * c) // 10000000000
        _constants.places = places
    return _constants.two, _constants.ten


def _logarithm(number, exponent, places):
    # ln(number * 10 ** exponent), with an error of some units
    two, ten = _logarithms(places)
    size = _size(number)
    shift = places - size + 1
    # From 1 to 10
    x = number * 10 ** shift if shift >= 0 else number // _ten(-shift)
    unit = 10 ** places
    halves = 0
    while x > unit * 4 // 3:
        x = x // 2
        halves += 1
    y = (x - unit) * unit // (x + unit)
    square = y * y // unit
    total = 0
    k = 1
    while y:
        total += y // k if y >= 0 else -(-y // k)
        y = y * square // unit if y >= 0 else -(-y * square // unit)
        k += 2
    return 2 * total + halves * two + (exponent + size - 1) * ten


def _exponential(x, places):
    # exp(x), as a number and its power of ten
    _, ten = _logarithms(places)
    power, x = divmod(x, ten)
    unit = 10 ** places
    # exp(x) = exp(x / 2 ** k) ** (2 ** k)
    k = 8 + places.bit_length()
    more = 10 ** (k + 5)
    x = x * more >> k
    fine = unit * more
    total = term = fine
    i = 1
    while term:
        term = term * x // fine // i
        total += term
        i += 1
    for _ in range(k):
        total = total * total // fine
    return total // more, power


def _certain(number, size, prec):
    # Whether an error of some units in the last places cannot change the rounding
    places = size - prec
    if places <= 3:
        return False
    half = 10 ** (places - 1) * 5
    rest = number % half
    return 1000 < rest < half - 1000


def _finished(sign, number, exponent, context):
    # A result that is not exact, rounded half to even as for all of these functions
    other = context.copy()
    other._rounding = ROUND_HALF_EVEN
    other._traps = 0
    other._flags = 0
    if number % 10 == 0:
        number += 1
    found = _fixed(sign, number, exponent, other)
    context._signal(other._flags)
    return found


def _ln(number, exponent, context):
    # Of a number that is not 1
    size = _size(number)
    prec = context._prec
    more = 8
    while True:
        # Near 1, the logarithm starts with zeros.
        places = prec + more + (size + 2 if -size <= exponent <= 0 else 0)
        found = _logarithm(number, exponent, places)
        digits = _size(abs(found))
        if _certain(abs(found), digits, prec):
            return 1 if found < 0 else 0, abs(found), -places
        more += 10 + more


def _exp_of(sign, number, exponent, context):
    # Of a number that is not 0
    prec = context._prec
    size = exponent + _size(number)
    if size > 21:
        # Too large for any context
        return _overflow(0, context) if sign == 0 else _fixed(0, 1, 2 * context.Etiny() - 10, context)
    if size < -prec - 1:
        # 1 and a bit more or less
        found = 10 ** (prec + 2)
        return _finished(0, found - 1 if sign else found + 1, -prec - 2, context)
    more = 8
    while True:
        places = prec + more + max(size, 0)
        x = number * 10 ** (exponent + places) if exponent + places >= 0 else number // _ten(-(exponent + places))
        found, power = _exponential(-x if sign else x, places)
        if _certain(found, _size(found), prec):
            return _finished(0, found, power - places, context)
        more += 10 + more


def _power(a, b, context):
    if a._kind > 1 or b._kind > 1:
        return _nan(a, b, context)
    whole = b._kind == 0 and b._is_integer()
    odd = whole and b._is_odd()
    sign = 1 if a._sign and odd else 0
    if b._kind == 0 and b._int == 0:
        if a._kind == 0 and a._int == 0:
            return context._invalid()
        return _new(0, 1, 0)
    if a._sign and (a._kind or a._int) and not whole:
        if b._kind == 0 or a._kind == 0:
            return context._invalid()
    if a._kind == 0 and a._int == 0 or a._kind == 1:
        # 0 or infinity
        if (a._kind == 1) == (b._sign == 0):
            if a._kind == 0:
                context._flags |= _ZERO if False else 0
            return _special(sign, 1)
        return _new(sign, 0, 0)
    # The size of a compared to 1
    size = _compared(a.copy_abs(), _new(0, 1, 0))
    if b._kind:
        if size == 0:
            context._signal(_INEXACT | _ROUNDED)
            return _new(0, 10 ** (context._prec - 1), 1 - context._prec)
        return _special(0, 1) if (size > 0) == (b._sign == 0) else _new(0, 0, 0)
    if size == 0 and (whole or not a._sign):
        if whole and b._sign == 0:
            # A power of 1.00 has more places.
            times = int(b) if b._exp + _size(b._int) < 12 else context._prec
            places = max(a._exp * times, 1 - context._prec)
            if a._exp * times < places:
                context._signal(_ROUNDED)
            return _new(sign, _ten(-places), places)
        if whole and (b._sign or a._exp == 0):
            return _new(sign, 1, 0)
        context._signal(_INEXACT | _ROUNDED)
        return _new(sign, 10 ** (context._prec - 1), 1 - context._prec)
    if whole and b._exp + _size(b._int) <= 10:
        found = _whole_power(a, abs(int(b)), b._sign, sign, context)
        if found is not None:
            return found
    return _real_power(a, b, sign, context)


def _whole_power(a, times, inverse, sign, context):
    # None if there are too many digits to do this exactly
    number, exponent = _stripped(a._int, a._exp, a._exp + 1000000)
    if _size(number) * times > 4 * context._prec + 60 and number != 1:
        return None
    if not inverse:
        return _fixed(sign, a._int ** times, a._exp * times, context)
    # If 1 / a has few digits, the power of that is exact.
    shift = 4 * _size(number) + 4
    quotient, rest = divmod(10 ** shift, number)
    if rest == 0:
        quotient, at = _stripped(quotient, -exponent - shift, max(-a._exp, -exponent - shift))
        return _fixed(sign, quotient ** times, at * times, context)
    power = number ** times
    shift = context._prec + 3 + _size(power)
    quotient, rest = divmod(10 ** shift, power)
    at = -exponent * times - shift
    if rest:
        if quotient % 5 == 0:
            quotient += 1
        return _fixed(sign, quotient, at, context)
    quotient, at = _stripped(quotient, at, 0 if at < 0 else at)
    return _fixed(sign, quotient, at, context)


def _real_power(a, b, sign, context):
    # exp(b * ln(a))
    prec = context._prec
    size = _size(a._int)
    width = a._exp + size - 1
    limit = b._exp + _size(b._int) + _size(abs(width) + 1)
    if b._exp + _size(b._int) > 25:
        larger = (_compared(a.copy_abs(), _new(0, 1, 0)) > 0) == (b._sign == 0)
        return _overflow(sign, context) if larger else _fixed(sign, 1, 2 * context.Etiny() - 10, context)
    more = 10
    while True:
        places = prec + more + max(limit, 0) + (size + 2 if -size <= a._exp <= 0 else 0)
        x = _logarithm(a._int, a._exp, places) * b._int
        x = x * 10 ** b._exp if b._exp >= 0 else x // _ten(-b._exp)
        if b._sign:
            x = -x
        if abs(x) >= 10 ** (places + 21):
            return _overflow(sign, context) if x > 0 else _fixed(sign, 1, 2 * context.Etiny() - 10, context)
        found, power = _exponential(x, places)
        if _certain(found, _size(found), prec):
            return _finished(sign, found, power - places, context)
        if more > 2 * prec + 40:
            # An exact result such as 4 ** 0.5
            drop = _size(found) - prec
            near = (found + 10 ** drop // 2) // 10 ** drop
            context._signal(_INEXACT | _ROUNDED)
            return _fixed(sign, near, power - places + drop, context)
        more += 10 + more


def _power_modulo(a, b, m, context):
    if a._kind > 1 or b._kind > 1 or m._kind > 1:
        return _nan(a if a._kind > 1 else b, b if b._kind > 1 else m, context)
    valid = not (a._kind or b._kind or m._kind)
    if not valid or not (a._is_integer() and b._is_integer() and m._is_integer()) or b._sign and b._int or m._int == 0:
        return context._invalid()
    modulus = abs(int(m))
    if a._int == 0 and b._int == 0 or _size(modulus) > context._prec:
        return context._invalid()
    found = pow(abs(int(a)), int(b), modulus)
    return _new(1 if a._sign and b._is_odd() else 0, found, 0)


def _converted(value, context):
    # The attributes for a value that is not an integer
    if isinstance(value, Decimal):
        return value._sign, value._int, value._exp, value._kind
    if isinstance(value, str):
        sign, number, exponent, kind = _parse(value)
        if kind > 0 or kind == 0 and -100 < exponent < 100 and number < _MOST:
            return sign, number, exponent, kind
        used = getcontext() if context is None else context
        if kind < 0:
            used._signal(_INVALID, "ConversionSyntax")
            kind = 2
        elif not -MAX_PREC * 2 < exponent + _size(number) - 1 <= MAX_EMAX:
            if exponent > 0 or number:
                used._signal(_INVALID, "InvalidOperation")
                return 0, 0, 0, 2
        return sign, number, exponent, kind
    if isinstance(value, float):
        used = getcontext() if context is None else context
        used._signal(_FLOAT)
        return _from_float(value)
    if isinstance(value, (tuple, list)):
        return _from_parts(list(value))
    raise TypeError(f"conversion from {type(value).__name__} to Decimal is not supported")


def _from_float(value):
    if value != value:
        return 0, 0, 0, 2
    sign = 1 if str(value)[0] == "-" else 0
    if value in (float("inf"), float("-inf")):
        return sign, 0, 0, 1
    top, bottom = abs(value).as_integer_ratio()
    # The bottom is a power of 2.
    places = bottom.bit_length() - 1
    return sign, top * 5 ** places, -places, 0


def _from_parts(parts):
    if len(parts) != 3:
        raise ValueError("argument must be a sequence of length 3")
    sign, digits, exponent = parts
    if not isinstance(sign, int) or sign not in (0, 1):
        raise ValueError("sign must be an integer with the value 0 or 1")
    if isinstance(digits, (int, str)):
        raise ValueError("coefficient must be a tuple of digits")
    number = 0
    for digit in digits:
        if not 0 <= digit <= 9:
            raise ValueError("coefficient must be a tuple of digits")
        number = number * 10 + digit
    if isinstance(exponent, int):
        return int(sign), number, int(exponent), 0
    if isinstance(exponent, str) and exponent in ("F", "n", "N"):
        kind = {"F": 1, "n": 2, "N": 3}[exponent]
        return int(sign), 0 if kind == 1 else number, 0, kind
    raise ValueError("string argument in the third position must be 'F', 'n' or 'N'")


class Decimal:
    def __init__(self, value="0", context=None, *, _sign=-1, _exp=0):
        if isinstance(value, int):
            number = int(value)
            sign, exponent, kind = _sign, _exp, 0
            # Otherwise it comes from `_new`.
            if _sign < 0:
                sign = 0
                if number < 0:
                    sign = 1
                    number = -number
        else:
            sign, number, exponent, kind = _converted(value, context)
        # Each is set once, so the compiler knows that it is there.
        self._sign = sign
        self._int = number
        self._exp = exponent
        # 0 for a number, 1 for infinity, 2 for NaN and 3 for sNaN
        self._kind = kind

    @classmethod
    def from_float(cls, f, /):
        if isinstance(f, int):
            return Decimal(f)
        if isinstance(f, float):
            return _exact(f)
        raise TypeError("argument must be int or float")

    def _plus(self, flip, context):
        if self._kind > 1:
            return _nan(self, self, context)
        if self._kind:
            return _special(self._sign ^ flip, 1)
        if self._int == 0:
            return _fixed(1 if context._rounding == ROUND_FLOOR and self._sign ^ flip else 0, 0, self._exp, context)
        return _fixed(self._sign ^ flip, self._int, self._exp, context)

    def _quiet(self, context):
        found = _special(self._sign, 2)
        size = context._prec - context._clamp
        found._int = self._int if self._int == 0 or _size(self._int) <= size else self._int % 10 ** size
        return found

    def _is_integer(self):
        if self._kind:
            return False
        return self._exp >= 0 or self._int == 0 or -self._exp < _size(self._int) and self._int % _ten(-self._exp) == 0

    def _is_odd(self):
        # Only for integers
        if self._exp > 0 or self._int == 0:
            return False
        return self._int // _ten(-self._exp) % 2 == 1

    def __add__(self, other):
        if isinstance(other, (Decimal, int)):
            return _add(self, _decimal(other), 0, getcontext())
        return NotImplemented

    def __radd__(self, other):
        if isinstance(other, int):
            return _add(_decimal(other), self, 0, getcontext())
        return NotImplemented

    def __sub__(self, other):
        if isinstance(other, (Decimal, int)):
            return _add(self, _decimal(other), 1, getcontext())
        return NotImplemented

    def __rsub__(self, other):
        if isinstance(other, int):
            return _add(_decimal(other), self, 1, getcontext())
        return NotImplemented

    def __mul__(self, other):
        if isinstance(other, (Decimal, int)):
            return _multiply(self, _decimal(other), getcontext())
        return NotImplemented

    def __rmul__(self, other):
        if isinstance(other, int):
            return _multiply(_decimal(other), self, getcontext())
        return NotImplemented

    def __truediv__(self, other):
        if isinstance(other, (Decimal, int)):
            return _divide(self, _decimal(other), getcontext())
        return NotImplemented

    def __rtruediv__(self, other):
        if isinstance(other, int):
            return _divide(_decimal(other), self, getcontext())
        return NotImplemented

    def __floordiv__(self, other):
        if isinstance(other, (Decimal, int)):
            return _divide_int(self, _decimal(other), getcontext())
        return NotImplemented

    def __rfloordiv__(self, other):
        if isinstance(other, int):
            return _divide_int(_decimal(other), self, getcontext())
        return NotImplemented

    def __mod__(self, other):
        if isinstance(other, (Decimal, int)):
            return _remainder(self, _decimal(other), getcontext())
        return NotImplemented

    def __rmod__(self, other):
        if isinstance(other, int):
            return _remainder(_decimal(other), self, getcontext())
        return NotImplemented

    def __divmod__(self, other):
        if isinstance(other, (Decimal, int)):
            return _divmod(self, _decimal(other), getcontext())
        raise TypeError(f"unsupported operand type(s) for divmod(): 'decimal.Decimal' and '{type(other).__name__}'")

    def __pow__(self, other, modulo=None):
        if isinstance(other, (Decimal, int)):
            if modulo is not None:
                return _power_modulo(self, _decimal(other), _decimal(modulo), getcontext())
            return _power(self, _decimal(other), getcontext())
        return NotImplemented

    def __rpow__(self, other):
        if isinstance(other, int):
            return _power(_decimal(other), self, getcontext())
        return NotImplemented

    def __neg__(self):
        return self._plus(1, getcontext())

    def __pos__(self):
        return self._plus(0, getcontext())

    def __abs__(self):
        return self._plus(self._sign, getcontext())

    def __bool__(self):
        return self._kind != 0 or self._int != 0

    def _equals(self, other):
        if self._kind > 1 or other._kind > 1:
            if self._kind == 3 or other._kind == 3:
                getcontext()._signal(_INVALID)
            return False
        return _compared(self, other) == 0

    def _order(self, other):
        # 2 if there is none
        if self._kind > 1 or other._kind > 1:
            getcontext()._signal(_INVALID)
            return 2
        return _compared(self, other)

    def __eq__(self, other):
        if isinstance(other, Decimal):
            return self._equals(other)
        if isinstance(other, (int, float)):
            return self._equals(_number(other, True))
        return NotImplemented

    def __lt__(self, other):
        if isinstance(other, (Decimal, int, float)):
            return self._order(_number(other)) == -1
        return NotImplemented

    def __le__(self, other):
        if isinstance(other, (Decimal, int, float)):
            return self._order(_number(other)) in (-1, 0)
        return NotImplemented

    def __gt__(self, other):
        if isinstance(other, (Decimal, int, float)):
            return self._order(_number(other)) == 1
        return NotImplemented

    def __ge__(self, other):
        if isinstance(other, (Decimal, int, float)):
            return self._order(_number(other)) in (0, 1)
        return NotImplemented

    def __hash__(self):
        if self._kind == 3:
            raise TypeError("Cannot hash a signaling NaN value")
        if self._kind == 2:
            return 0
        if self._kind == 1:
            return -314159 if self._sign else 314159
        # As the documentation says for all numbers
        modulus = 2305843009213693951
        if self._exp >= 0:
            power = pow(10, self._exp, modulus)
        else:
            power = pow(pow(10, modulus - 2, modulus), -self._exp, modulus)
        found = self._int % modulus * power % modulus
        if self._sign:
            found = -found
        return -2 if found == -1 else found

    def __int__(self):
        if self._kind == 1:
            raise OverflowError("cannot convert Infinity to integer")
        if self._kind:
            raise ValueError("cannot convert NaN to integer")
        number = self._int * 10 ** self._exp if self._exp >= 0 else self._towards_zero()
        return -number if self._sign else number

    def _towards_zero(self):
        if -self._exp > _size(self._int):
            return 0
        return self._int // _ten(-self._exp)

    def __trunc__(self):
        return int(self)

    def __float__(self):
        if self._kind == 3:
            raise ValueError("cannot convert signaling NaN to float")
        return float(("-" if self._sign else "") + "nan" if self._kind == 2 else self._text(False, getcontext()))

    def _rounded(self, rounding):
        # To an integer
        if self._kind == 1:
            raise OverflowError("cannot convert Infinity to integer")
        if self._kind:
            raise ValueError("cannot convert NaN to integer")
        return int(self._integral(rounding))

    def _integral(self, rounding):
        if self._exp >= 0:
            return self
        if -self._exp > _size(self._int) + 1:
            up = self._int != 0 and _rounds_up(rounding, self._sign, 0, 1, 10)
            return _new(self._sign, 1 if up else 0, 0)
        number, _ = _shorter(self._sign, self._int, -self._exp, rounding)
        return _new(self._sign, number, 0)

    def __floor__(self):
        return self._rounded(ROUND_FLOOR)

    def __ceil__(self):
        return self._rounded(ROUND_CEILING)

    def __round__(self, ndigits=None):
        if ndigits is None:
            return self._rounded(ROUND_HALF_EVEN)
        return self.quantize(_new(0, 1, -ndigits))

    def _text(self, engineering, context):
        sign = "-" if self._sign else ""
        if self._kind == 1:
            return sign + "Infinity"
        if self._kind:
            return sign + ("NaN" if self._kind == 2 else "sNaN") + (str(self._int) if self._int else "")
        digits = str(self._int)
        left = self._exp + len(digits)
        if self._exp <= 0 and left > -6:
            point = left
        elif not engineering:
            point = 1
        elif self._int == 0:
            point = (left + 1) % 3 - 1
        else:
            point = (left - 1) % 3 + 1
        if point <= 0:
            text = "0." + "0" * -point + digits
        elif point >= len(digits):
            text = digits + "0" * (point - len(digits))
        else:
            text = digits[:point] + "." + digits[point:]
        if left != point:
            text += f"{'E' if context._capitals else 'e'}{left - point:+d}"
        return sign + text

    def __str__(self):
        return self._text(False, getcontext())

    def __repr__(self):
        return f"Decimal('{self._text(False, getcontext())}')"

    def to_eng_string(self, context=None):
        return self._text(True, getcontext() if context is None else context)

    def __format__(self, spec):
        return _formatted(self, spec)

    def as_tuple(self):
        digits = tuple([int(digit) for digit in str(self._int)])
        if self._kind:
            if self._kind > 1 and self._int == 0:
                digits = digits[:0]
            return DecimalTuple(self._sign, digits, {1: "F", 2: "n", 3: "N"}[self._kind])
        return DecimalTuple(self._sign, digits, self._exp)

    def as_integer_ratio(self):
        if self._kind == 1:
            raise OverflowError("cannot convert Infinity to integer ratio")
        if self._kind:
            raise ValueError("cannot convert NaN to integer ratio")
        number = -self._int if self._sign else self._int
        if self._exp >= 0:
            return number * 10 ** self._exp, 1
        top, exponent = _stripped(self._int, self._exp, 0)
        bottom = _ten(-exponent)
        for factor in (2, 5):
            while top % factor == 0 and bottom % factor == 0:
                top //= factor
                bottom //= factor
        return -top if self._sign else top, bottom

    @property
    def real(self):
        return self

    @property
    def imag(self):
        return _new(0, 0, 0)

    def conjugate(self):
        return self

    def canonical(self):
        return self

    def is_canonical(self):
        return True

    def is_finite(self):
        return self._kind == 0

    def is_infinite(self):
        return self._kind == 1

    def is_nan(self):
        return self._kind > 1

    def is_qnan(self):
        return self._kind == 2

    def is_snan(self):
        return self._kind == 3

    def is_signed(self):
        return self._sign == 1

    def is_zero(self):
        return self._kind == 0 and self._int == 0

    def is_normal(self, context=None):
        used = getcontext() if context is None else context
        return self._kind == 0 and self._int != 0 and self.adjusted() >= used._emin

    def is_subnormal(self, context=None):
        used = getcontext() if context is None else context
        return self._kind == 0 and self._int != 0 and self.adjusted() < used._emin

    def adjusted(self):
        if self._kind:
            return 0
        return self._exp + _size(self._int) - 1

    def number_class(self, context=None):
        if self._kind == 3:
            return "sNaN"
        if self._kind == 2:
            return "NaN"
        sign = "-" if self._sign else "+"
        if self._kind == 1:
            return sign + "Infinity"
        if self._int == 0:
            return sign + "Zero"
        return sign + ("Subnormal" if self.is_subnormal(context) else "Normal")

    def radix(self):
        return _new(0, 10, 0)

    def copy_abs(self):
        return self._with_sign(0)

    def copy_negate(self):
        return self._with_sign(1 - self._sign)

    def copy_sign(self, other, context=None):
        return self._with_sign(_decimal(other)._sign)

    def _with_sign(self, sign):
        found = _new(sign, self._int, self._exp)
        found._kind = self._kind
        return found

    def normalize(self, context=None):
        used = getcontext() if context is None else context
        if self._kind:
            return self._plus(0, used)
        found = _fixed(self._sign, self._int, self._exp, used)
        if found._kind:
            return found
        if found._int == 0:
            return _new(found._sign, 0, 0)
        most = used.Etop() if used._clamp else used._emax
        number, exponent = _stripped(found._int, found._exp, most)
        return _new(found._sign, number, exponent)

    def quantize(self, exp, rounding=None, context=None):
        used = getcontext() if context is None else context
        other = _decimal(exp)
        if self._kind or other._kind:
            if self._kind > 1 or other._kind > 1:
                return _nan(self, other, used)
            return self if self._kind and other._kind else used._invalid()
        target = other._exp
        if not used.Etiny() <= target <= used._emax:
            return used._invalid()
        if self._int == 0:
            return _fixed(self._sign, 0, target, used)
        if target <= self._exp:
            if self._exp - target + _size(self._int) > used._prec:
                return used._invalid()
            number, exact = self._int * 10 ** (self._exp - target), True
        else:
            how = used._rounding if rounding is None else rounding
            if target - self._exp > _size(self._int) + 1:
                number, exact = 1 if _rounds_up(how, self._sign, 0, 1, 10) else 0, False
            else:
                number, exact = _shorter(self._sign, self._int, target - self._exp, how)
        size = _size(number)
        if size > used._prec or target + size - 1 > used._emax:
            return used._invalid()
        signals = 0
        if target > self._exp:
            signals |= _ROUNDED
        if not exact:
            signals |= _INEXACT
        if number and target + size - 1 < used._emin:
            signals |= _SUBNORMAL
        if signals:
            used._signal(signals)
        return _new(self._sign, number, target)

    def same_quantum(self, other, context=None):
        other = _decimal(other)
        if self._kind or other._kind:
            return self._kind == 1 and other._kind == 1 or self._kind > 1 and other._kind > 1
        return self._exp == other._exp

    def to_integral_value(self, rounding=None, context=None):
        used = getcontext() if context is None else context
        if self._kind:
            return _nan(self, self, used) if self._kind > 1 else self
        return self._integral(used._rounding if rounding is None else rounding)

    def to_integral(self, rounding=None, context=None):
        return self.to_integral_value(rounding, context)

    def to_integral_exact(self, rounding=None, context=None):
        used = getcontext() if context is None else context
        found = self.to_integral_value(rounding, used)
        if self._kind == 0 and self._exp < 0:
            used._signal(_ROUNDED if _compared(found, self) == 0 else _ROUNDED | _INEXACT)
        return found

    def compare(self, other, context=None):
        used = getcontext() if context is None else context
        other = _decimal(other)
        if self._kind > 1 or other._kind > 1:
            return _nan(self, other, used)
        return _decimal(_compared(self, other))

    def compare_signal(self, other, context=None):
        used = getcontext() if context is None else context
        other = _decimal(other)
        if self._kind > 1 or other._kind > 1:
            used._signal(_INVALID)
            return _nan(self, other, used)
        return _decimal(_compared(self, other))

    def compare_total(self, other, context=None):
        other = _decimal(other)
        if self._sign != other._sign:
            return _decimal(-1 if self._sign else 1)
        found = self._total_order(other)
        return _decimal(-found if self._sign else found)

    def compare_total_mag(self, other, context=None):
        return self.copy_abs().compare_total(_decimal(other).copy_abs())

    def _total_order(self, other):
        # Of the sizes: numbers, infinity, sNaN, NaN
        rank = (0, 1, 3, 2)
        first, second = rank[self._kind], rank[other._kind]
        if first != second:
            return 1 if first > second else -1
        if first > 1:
            return (self._int > other._int) - (self._int < other._int)
        found = _compared(self.copy_abs(), other.copy_abs())
        if found == 0 and first == 0:
            return (self._exp > other._exp) - (self._exp < other._exp)
        return found

    def _greater(self, other, magnitude, sign, context):
        # max (1) and min (-1)
        if self._kind > 1 or other._kind > 1:
            if self._kind == 3 or other._kind == 3 or self._kind > 1 and other._kind > 1:
                return _nan(self, other, context)
            return (other if self._kind > 1 else self)._plus(0, context)
        found = _compared(self.copy_abs(), other.copy_abs()) if magnitude else _compared(self, other)
        if magnitude and found == 0:
            found = _compared(self, other)
        if found == 0:
            found = int(self.compare_total(other))
        chosen = self if found * sign >= 0 else other
        if chosen._kind:
            return chosen
        return _fixed(chosen._sign, chosen._int, chosen._exp, context)

    def max(self, other, context=None):
        return self._greater(_decimal(other), False, 1, getcontext() if context is None else context)

    def min(self, other, context=None):
        return self._greater(_decimal(other), False, -1, getcontext() if context is None else context)

    def max_mag(self, other, context=None):
        return self._greater(_decimal(other), True, 1, getcontext() if context is None else context)

    def min_mag(self, other, context=None):
        return self._greater(_decimal(other), True, -1, getcontext() if context is None else context)

    def remainder_near(self, other, context=None):
        used = getcontext() if context is None else context
        other = _decimal(other)
        if self._kind or other._kind or other._int == 0:
            return _remainder(self, other, used)
        quotient, rest, exponent = _whole_parts(self, other, used)
        if quotient < 0:
            return used._invalid("DivisionImpossible")
        low = min(exponent, other._exp)
        rest *= 10 ** (exponent - low)
        divisor = other._int * 10 ** (other._exp - low) if other._exp - low < used._prec * 3 + _size(rest + 1) else 0
        sign = self._sign
        if divisor and (2 * rest > divisor or 2 * rest == divisor and quotient % 2):
            rest = divisor - rest
            sign = 1 - sign
            if quotient + 1 >= 10 ** used._prec:
                return used._invalid("DivisionImpossible")
        return _fixed(sign, rest, low, used)

    def fma(self, other, third, context=None):
        used = getcontext() if context is None else context
        other = _decimal(other)
        third = _decimal(third)
        if self._kind or other._kind:
            if self._kind == 3 or other._kind == 3 or self._kind < 2 and other._kind < 2:
                product = _multiply(self, other, used)
            else:
                product = _nan(self, other, used)
        else:
            product = _new(self._sign ^ other._sign, self._int * other._int, self._exp + other._exp)
        return _add(product, third, 0, used)

    def sqrt(self, context=None):
        used = getcontext() if context is None else context
        if self._kind > 1:
            return _nan(self, self, used)
        if self._int == 0 and self._kind == 0:
            return _fixed(self._sign, 0, self._exp // 2, used)
        if self._sign:
            return used._invalid()
        if self._kind:
            return self
        ideal = self._exp // 2
        number, exponent = self._int, self._exp
        if exponent % 2:
            number *= 10
            exponent -= 1
        shift = max(used._prec + 1 - _size(number) // 2, 0)
        number *= 100 ** shift
        exponent -= 2 * shift
        root = _isqrt(number)
        half = exponent // 2
        if root * root == number:
            root, half = _stripped(root, half, ideal)
            return _half_even(0, root, half, used)
        if root % 5 == 0:
            root += 1
        return _half_even(0, root, half, used)

    def exp(self, context=None):
        used = getcontext() if context is None else context
        if self._kind > 1:
            return _nan(self, self, used)
        if self._kind:
            return _new(0, 0, 0) if self._sign else self
        if self._int == 0:
            return _new(0, 1, 0)
        return _exp_of(self._sign, self._int, self._exp, used)

    def ln(self, context=None):
        used = getcontext() if context is None else context
        if self._kind > 1:
            return _nan(self, self, used)
        if self._kind == 0 and self._int == 0:
            return _special(1, 1)
        if self._sign:
            return used._invalid()
        if self._kind:
            return self
        if _compared(self, _new(0, 1, 0)) == 0:
            return _new(0, 0, 0)
        sign, number, exponent = _ln(self._int, self._exp, used)
        return _finished(sign, number, exponent, used)

    def log10(self, context=None):
        used = getcontext() if context is None else context
        if self._kind > 1:
            return _nan(self, self, used)
        if self._kind == 0 and self._int == 0:
            return _special(1, 1)
        if self._sign:
            return used._invalid()
        if self._kind:
            return self
        number, exponent = _stripped(self._int, self._exp, self._exp + _size(self._int))
        if number == 1:
            return _fixed(1 if exponent < 0 else 0, abs(exponent), 0, used)
        size = _size(self._int)
        more = 8
        while True:
            places = used._prec + more + (size + 2 if -size <= self._exp <= 0 else 0)
            _, ten = _logarithms(places)
            found = _logarithm(self._int, self._exp, places) * 10 ** places
            sign = 1 if found < 0 else 0
            found = abs(found) // ten
            if _certain(found, _size(found), used._prec):
                return _finished(sign, found, -places, used)
            more += 10 + more

    def logb(self, context=None):
        used = getcontext() if context is None else context
        if self._kind > 1:
            return _nan(self, self, used)
        if self._kind:
            return self.copy_abs()
        if self._int == 0:
            used._signal(_ZERO)
            return _special(1, 1)
        found = self.adjusted()
        return _fixed(1 if found < 0 else 0, abs(found), 0, used)

    def scaleb(self, other, context=None):
        used = getcontext() if context is None else context
        other = _decimal(other)
        if self._kind > 1 or other._kind > 1:
            return _nan(self, other, used)
        if other._kind or other._exp != 0 or other._int > 2 * (used._emax + used._prec):
            return used._invalid()
        if self._kind:
            return self
        return _fixed(self._sign, self._int, self._exp + int(other), used)

    def _moved(self, other, turn, used):
        if self._kind > 1 or other._kind > 1:
            return _nan(self, other, used)
        if other._kind or other._exp != 0 or other._int > used._prec:
            return used._invalid()
        if self._kind:
            return self
        digits = str(self._int)[-used._prec:].zfill(used._prec)
        by = int(other)
        if turn:
            by %= used._prec
            digits = digits[by:] + digits[:by]
        elif by >= 0:
            digits = digits[by:] + "0" * by
        else:
            digits = digits[:by]
        return _new(self._sign, int("0" + digits), self._exp)

    def shift(self, other, context=None):
        return self._moved(_decimal(other), False, getcontext() if context is None else context)

    def rotate(self, other, context=None):
        return self._moved(_decimal(other), True, getcontext() if context is None else context)

    def _next(self, rounding, context):
        if self._kind > 1:
            return _nan(self, self, context)
        down = rounding == ROUND_FLOOR
        if self._kind:
            if self._sign == int(down):
                return self
            return _new(self._sign, 10 ** context._prec - 1, context.Etop())
        other = context.copy()
        other._rounding = rounding
        other._traps = 0
        found = _fixed(self._sign, self._int, self._exp, other)
        if found._kind or _compared(found, self) != 0:
            return found
        return _add(self, _new(int(down), 1, context.Etiny() - 1), 0, other)

    def next_minus(self, context=None):
        return self._next(ROUND_FLOOR, getcontext() if context is None else context)

    def next_plus(self, context=None):
        return self._next(ROUND_CEILING, getcontext() if context is None else context)

    def next_toward(self, other, context=None):
        used = getcontext() if context is None else context
        other = _decimal(other)
        if self._kind > 1 or other._kind > 1:
            return _nan(self, other, used)
        found = _compared(self, other)
        if found == 0:
            return self.copy_sign(other)
        result = self.next_minus(used) if found > 0 else self.next_plus(used)
        if result._kind:
            used._signal(_OVERFLOW | _INEXACT | _ROUNDED)
        elif result.adjusted() < used._emin:
            signals = _UNDERFLOW | _SUBNORMAL | _INEXACT | _ROUNDED
            used._signal(signals | _CLAMPED if result._int == 0 else signals)
        return result

    def _is_logical(self):
        return self._kind == 0 and self._sign == 0 and self._exp == 0 and not str(self._int).strip("01")

    def _logical(self, other, name, used):
        if not self._is_logical() or not other._is_logical():
            return used._invalid()
        first, second = str(self._int).zfill(used._prec), str(other._int).zfill(used._prec)
        digits = []
        for a, b in zip(first[-used._prec:], second[-used._prec:]):
            if name == "and":
                one = a == "1" and b == "1"
            elif name == "or":
                one = a == "1" or b == "1"
            else:
                one = a != b
            digits.append("1" if one else "0")
        return _new(0, int("".join(digits)), 0)

    def logical_and(self, other, context=None):
        return self._logical(_decimal(other), "and", getcontext() if context is None else context)

    def logical_or(self, other, context=None):
        return self._logical(_decimal(other), "or", getcontext() if context is None else context)

    def logical_xor(self, other, context=None):
        return self._logical(_decimal(other), "xor", getcontext() if context is None else context)

    def logical_invert(self, context=None):
        used = getcontext() if context is None else context
        return self._logical(_new(0, (10 ** used._prec - 1) // 9, 0), "xor", used)


def _half_even(sign, number, exponent, context):
    other = context.copy()
    other._rounding = ROUND_HALF_EVEN
    other._traps = 0
    other._flags = 0
    found = _fixed(sign, number, exponent, other)
    if other._flags:
        context._signal(other._flags)
    return found


def _number(x, quiet=False):
    if isinstance(x, float):
        if quiet:
            getcontext()._flags |= _FLOAT
        else:
            getcontext()._signal(_FLOAT)
        return _exact(x)
    return _decimal(x)


def _exact(number):
    sign, top, exponent, kind = _from_float(number)
    return _special(sign, kind) if kind else _new(sign, top, exponent)


# ---- Formats ----


def _grouped(digits, separator, width):
    # Groups of three. Zeros fill it up to a width, without a separator at the start.
    parts = []
    while len(digits) > 3:
        parts.append(digits[-3:])
        digits = digits[:-3]
        width -= 4
    while separator and width > len(digits):
        if len(digits) < 3:
            digits = "0" + digits
        else:
            if width < 5:
                width = 5
            parts.append(digits)
            digits = ""
            width -= 4
            if width <= 0:
                break
    if digits:
        parts.append(digits)
    parts.reverse()
    return separator.join(parts)


def _formatted(number, spec):
    at = 0
    fill, align, sign = " ", ">", "-"
    given = False
    if len(spec) > 1 and spec[1] in "<>=^":
        fill, align, at, given = spec[0], spec[1], 2, True
    elif spec and spec[0] in "<>=^":
        align, at, given = spec[0], 1, True
    if spec[at:at + 1] in ("+", "-", " ") and at < len(spec):
        sign = spec[at]
        at += 1
    no_zero = spec[at:at + 1] == "z"
    if no_zero:
        at += 1
    zeros = spec[at:at + 1] == "0"
    if zeros:
        if given:
            raise ValueError("invalid format string")
        at += 1
        fill, align = "0", "="
    start = at
    while spec[at:at + 1].isdecimal():
        at += 1
    width = int(spec[start:at] or "0")
    separator = ""
    if spec[at:at + 1] == ",":
        separator = ","
        at += 1
    places = -1
    if spec[at:at + 1] == ".":
        start = at = at + 1
        while spec[at:at + 1].isdecimal():
            at += 1
        if start == at:
            raise ValueError("invalid format string")
        places = int(spec[start:at])
    kind = spec[at:]
    if kind not in ("", "e", "E", "f", "F", "g", "G", "n", "%"):
        raise ValueError("invalid format string")
    if kind == "n":
        if separator:
            raise ValueError("invalid format string")
        kind = "g"
    context = getcontext()
    rounding = context._rounding
    negative = number._sign
    if number._kind:
        if zeros:
            fill, align = " ", ">"
        text = "Infinity" if number._kind == 1 else ("NaN" if number._kind == 2 else "sNaN") + (str(number._int) if number._int else "")
        whole, rest = text, ""
        separator = ""
        zeros = False
    else:
        digits, exponent = number._int, number._exp
        mark = ("E" if context._capitals else "e") if kind == "" else "E" if kind in "EG" else "e"
        if kind == "%":
            exponent += 2
        if places >= 0:
            size = _size(digits)
            if kind in ("e", "E"):
                digits, exponent = _places(negative, digits, exponent, size - 1 - places, rounding, digits != 0)
                if _size(digits) > places + 1:
                    digits //= 10
                    exponent += 1
                if number._int == 0:
                    exponent = number._exp
                    digits = 0
            elif kind in ("f", "F", "%"):
                digits, exponent = _places(negative, digits, exponent, -places - exponent, rounding, True)
            elif size > max(places, 1):
                wanted = max(places, 1)
                digits, exponent = _places(negative, digits, exponent, size - wanted, rounding, False)
                if _size(digits) > wanted:
                    digits //= 10
                    exponent += 1
        if no_zero and digits == 0:
            negative = 0
        text = str(digits)
        left = exponent + len(text)
        if kind in ("e", "E"):
            point = 1 if digits or places < 0 else 1 - places
            if digits == 0 and places > 0:
                text = "0" * (places + 1)
                point = 1
                left = exponent + 1 + (0 if places < 0 else 0)
        elif kind in ("f", "F", "%"):
            point = left
        elif exponent <= 0 and left > -6:
            point = left
        else:
            point = 1
        if point <= 0:
            whole, rest = "0", "0" * -point + text
        elif point >= len(text):
            whole, rest = text + "0" * (point - len(text)), ""
        else:
            whole, rest = text[:point], text[point:]
        if rest:
            rest = "." + rest
        if left != point or kind in ("e", "E"):
            rest += f"{mark}{left - point:+d}"
        if kind == "%":
            rest += "%"
    before = "-" if negative else "" if sign == "-" else sign
    if zeros:
        whole = _grouped(whole, separator, width - len(before) - len(rest)) if separator else whole.zfill(width - len(before) - len(rest))
    elif separator:
        whole = _grouped(whole, separator, 0)
    body = whole + rest
    missing = width - len(before) - len(body)
    if missing <= 0:
        return before + body
    if align == "<":
        return before + body + fill * missing
    if align == "=":
        return before + fill * missing + body
    if align == "^":
        return fill * (missing // 2) + before + body + fill * (missing - missing // 2)
    return fill * missing + before + body


def _places(sign, digits, exponent, drop, rounding, pad):
    # Without the last digits, or with more zeros
    if drop > 0:
        if drop > _size(digits) + 1:
            return 1 if digits and _rounds_up(rounding, sign, 0, 1, 10) else 0, exponent + drop
        found, _ = _shorter(sign, digits, drop, rounding)
        return found, exponent + drop
    if pad:
        return digits * _ten(-drop), exponent + drop
    return digits, exponent
