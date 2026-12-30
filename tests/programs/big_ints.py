import math
print(2**100, -2**100, 2**64 - 1, -2**63, -9223372036854775808, 9223372036854775808)
print(9223372036854775807 + 1, 1 << 70, 0xffffffffffffffffffff, 10**30 // 7, 10**30 % 7)
def fact(n):
    return 1 if n < 2 else n * fact(n - 1)
def fact2(n):
    r = 1
    for i in range(2, n + 1):
        r *= i
    return r
def fact3(n):
    if n <= 1:
        return 1
    return n * fact3(n - 1)
print(fact(30), fact2(50), fact3(25), fact(5), math.factorial(40), math.factorial(3))
print(fact2(200))
def fib(n):
    a, b = 0, 1
    for _ in range(n):
        a, b = b, a + b
    return a
print([fib(i) for i in range(20)], fib(100), fib(300))
def gen():
    a, b = 0, 1
    while True:
        yield a
        a, b = b, a + b
for i, x in enumerate(gen()):
    if i > 95: print(x)
    if i > 98: break
x = 1
while x < 10**25:
    x *= 7
print(x, x % 10, x // 3, x / 3, x > 5, 5 > x, x == x + 0, x != 3)
print(math.comb(100, 50), math.perm(30, 25), math.comb(5, 2), math.lcm(2**40, 3**20, 5**9, 77), math.gcd(2**80, 2**70 * 3))
print(math.isqrt(10**41), math.isqrt(17), math.log(10**400), math.log2(2**2000), math.log10(10**500), math.sqrt(10**40))
b = 2**70
print(b & 255, b | 1, b ^ b, b >> 60, b << 3, ~b, -b, +b, abs(-b), -b >> 3, -b // 7, -b % 7, b % -7, divmod(b, 1000), divmod(-b, b - 1))
print(hash(b), hash(2**61 - 1), hash(-b), hash(2**200 + 5), hash(-1), hash(5 * b // b))
print(b.bit_length(), (5).bit_length(), (255).bit_count(), (2**64 - 1).bit_count(), b.to_bytes(10, "little"), int.from_bytes(b"\x01" * 12, "big"))
print((-5).to_bytes(3, "big", signed=True), int.from_bytes(b"\xff\xfe", "big", signed=True), (1024).to_bytes(2))
print(float(b), int(1e30), b == 2.0**70, b < 1e10, 1e10 < b, b + 0.5, b * 1.5, 1.5 - b, b ** 0.5, b ** 2, 2.0 ** 5)
print(str(b), repr(b), f"{b}", f"{b:,}", f"{b:x}", f"{b:#X}", f"{b:o}", f"{b:b}", f"{b:_}", f"{b:e}", f"{b:.3f}", f"{b:>30}", f"{b:+d}", f"{b:030d}", f"{-b:_x}")
print("%d %s %x %5.2f %o %r" % (b, b, b, b, b, b))
print(hex(b), oct(b), bin(b), hex(-255), bin(5), oct(8), hex(True))
print(int("123456789012345678901234567890"), int("0x" + "f" * 20, 16) if False else 0)
print(pow(3, 200), pow(3, 200, 10**20), pow(b, -1, 10**9 + 7), pow(2, 100, 7))
print(bool(b), not b, b and 1, 0 or b, [b, 1, 2], (b, 1), {b: 1, 2: b}, {b, 5})
print(sum([b, b, 1]), max(b, 3), min(b, 3), max([1, b, 2]), sorted([b, 3, -b, 7]), sum(x * b for x in range(4)))
print(b in [1, 2, b], 3 in {b, 3}, {b: "x"}[2**70], {3: 4, b: 1}[3], [b].index(b), [b, b].count(b))
print(type(b).__name__, isinstance(b, int), isinstance(b, float), b is None)
xs = [1, 2, 3]
xs.append(b)
print(xs, xs[b % 2], "ab" * (b // b), xs[:b], xs[-b:])
n = None
n = b
print(n, n is None)
def maybe(k):
    if k: return 2**80
    return None
print(maybe(1), maybe(0))
print(round(b), round(b, 2) if False else 1, b.conjugate(), (7).is_integer())
d = {}
for i in range(5):
    d[i] = 3**(i * 20) if i > 100 else 10**25 + i
print(d, 10**25 + 3 in d.values())
class P:
    def __init__(self, v): self.v = v
    def __hash__(self): return self.v * 10**20
    def __eq__(self, o): return self.v == o.v
    def __len__(self): return 2**70 >> 68
print({P(1): 2}[P(1)], len(P(3)))

class Down:
    def __init__(self, n): self.n = n
    def __next__(self):
        if self.n == 0: raise StopIteration
        self.n -= 1
        return self.n
e = Down(1)
print(next(e, None), next(e, None), next(e, 2**70), next(Down(5), 2**70))
print(bytes([b % 256, b - b + 7]), bytes(x * b // b for x in [1, 2, 3]))
memo = {0: 0, 1: 1}
def quick(n):
    if n not in memo:
        memo[n] = quick(n - 1) + quick(n - 2)
    return memo[n]
def product(n):
    if n == 0:
        result = 1
    else:
        result = n * product(n - 1)
    return result
print(quick(150), quick(10), product(30))
