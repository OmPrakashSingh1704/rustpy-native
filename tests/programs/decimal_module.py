from decimal import Decimal, getcontext, localcontext, InvalidOperation, DivisionByZero, ROUND_HALF_UP, ROUND_UP, Context, Inexact
D = Decimal
a = D("1.10"); b = D("2.25")
print(a + b, a - b, a * b, a / b, b // a, b % a, -a, abs(-a), a ** 2)
print(repr(a + 1), 1 - a, 2 * a, 1 / D(3), D(0.1), D(7), D((1, (1, 2, 3), -2)))
print(a < b, a == D("1.1"), a > 1, a <= 1.5, sorted([b, a]), max(a, b), sum([a, b]), hash(D(5)) == hash(5))
print(b.quantize(D("0.1")), b.quantize(D("0.1"), ROUND_HALF_UP), b.quantize(D("1"), rounding=ROUND_UP), round(b, 1), round(b), int(b), float(b))
print(D(2).sqrt(), D(1).exp(), D(10).ln(), D(2).log10(), D(2) ** D("0.5"))
print(f"{b:.1f} {b:10.3f} {D('1234567.891'):,.2f} {b:e} {b:%}", D("1E+5").normalize(), D("100").normalize())
getcontext().prec = 6
print(D(1) / 7, getcontext())
with localcontext() as ctx:
    ctx.prec = 42
    print(D(1) / 7)
print(D(1) / 7)
with localcontext(prec=3): print(D(1) / 7)
try: D(1) / 0
except DivisionByZero as e: print("zero", e)
try: D(1) / 0
except ZeroDivisionError as e: print("zero", e)
try: D("x")
except InvalidOperation as e: print("invalid", e)
print(getcontext().flags[Inexact], getcontext().traps[DivisionByZero])
getcontext().traps[DivisionByZero] = False
print(D(1) / 0, D("-inf"), D("nan"), D("nan") == D("nan"))
print(a.as_tuple(), a.as_integer_ratio(), a.adjusted(), a.is_finite())
d = {D("1.0"): "x"}
print(d[D("1.00")], d[D(1)], D("1.0") in d)
print(str(D("0E-10")), D("0.000001"), D("1E-7"), D("12E3"), bool(D(0)))

from decimal import *
import decimal, copy
c = Context(prec=5, rounding=ROUND_DOWN, traps=[Inexact]); print(c, c.divide(1, 4), c.add(Decimal("1"), 2))
try: c.divide(1, 3)
except Inexact as e: print("inexact", e)
setcontext(ExtendedContext); print(Decimal(1) / 0, Decimal(0) / 0, getcontext().prec); setcontext(BasicContext); print(getcontext())
setcontext(DefaultContext.copy()); print(getcontext().prec, MAX_PREC > 10**17, MIN_EMIN, MAX_EMAX, HAVE_THREADS)
D = Decimal
for s in (D("1.5"), D("-0"), D("1E+3"), D("NaN"), D("sNaN12"), D("-Infinity")): print(repr(s), str(s), s.is_nan(), s.is_qnan(), s.is_snan(), s.is_infinite(), s.is_normal(), s.is_subnormal(), s.is_canonical(), s.radix(), bool(s), s.as_tuple())
print(D("1010").logical_and(D("1100")), D("1010").logical_or(D("1")), D("10").logical_xor(D("11")), D("101").logical_invert(), D("12345").shift(2), D("12345").rotate(-2))
print(D(10) ** -2, 2 ** D(3), divmod(D(7), 2), 7 // D(2), 7 % D(2), D(7).compare_signal(8), D("1.20").canonical(), D("2.5").to_integral(), D("2.5").to_integral(ROUND_UP))
print(D.from_float(0.1), D("3.14").as_integer_ratio(), copy.copy(D(1)), copy.deepcopy([D(1)]), round(D("2.675"), 2), round(D("3.5")), D("1e400") * 1)
for f in ("", "f", ".0f", "08.2f", "+", " ", "<10", "^10.1f", ">+10,.3f", "g", "G", "E", "%", ".1%", "n", "_<8", "=+8", ",", ".3"): print(f, "[" + format(D("-1234.5678"), f) + "]", "[" + format(D("0.00012"), f) + "]")
try: format(D(1), "x")
except ValueError as e: print(e)
import math; print(math.floor(D("2.7")), math.ceil(D("2.1")), math.trunc(D("-2.7")), math.sqrt(D(4)), sum([D("0.1")] * 3), sum((D("0.1") for _ in range(3)), D(0)), sum([], D(0)), min(D(1), D("0.5")), abs(D(-1)), sorted([D(3), D(1)]), max([D(1), D(2)]))
print(D("0.1") + D("0.2") == D("0.3"), D(1) == 1.0, D("0.1") == 0.1, D(1).compare(2), f"{D('1.23456'):.2f}", "%s" % D("1.5"), int(D("1e20")), D(1).sqrt().exp().quantize(D("1.0000")))
try: D("abc")
except decimal.InvalidOperation as e: print(repr(e))
try: D(1) + "1"
except TypeError as e: print("type")

# Texts that are written out
print(Decimal("-0"), Decimal("-0.00"), Decimal("007.50"), Decimal(".5"), Decimal("5."), Decimal("-1.5") + 1)
print(Decimal("123456789012345"), Decimal("1234567890123456789.5"), Decimal("1e3"), Decimal(" 1 "), Decimal("+2"))
print(Decimal("999999999999999") + Decimal("0.000000000000001"), Decimal("1.5") - Decimal("1.50"), Decimal("-1") * 0)
with localcontext() as context:
    context.prec = 3
    print(Decimal("1.2345"), Decimal("1.2345") + 0, Decimal("1.2345") * Decimal("1.1"), Decimal("10.05") + Decimal("1.0"))
