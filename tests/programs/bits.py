# Bitwise operators.
for a, b in [(12, 10), (-12, 10), (5, 0), (-1, 3), (9223372036854775807, -9223372036854775807)]:
    print(a & b, a | b, a ^ b, ~a, ~b, a >> 1, b >> 2)
print(1 << 10, -3 << 4, 1 << 62, -1 << 63, 0 << 100, 5 >> 100, -5 >> 100, -5 >> 1, 7 >> 0)
print(True & False, True | False, True ^ True, True & 3, 2 | True, ~(True and False), True << 3)
print(1 | 2 ^ 3 & 4 << 1 + 1, 1 + 1 << 2, 6 & 3 == 3, 5 & 6 > 3, -1 ^ 2, not 1 & 2, 2 ** 3 | 1)
x = 0b1010
x |= 1
x &= ~2
x ^= 0xFF
x <<= 3
x >>= 1
print(x, f"{x:b}", bin_count := 0)
n = 255
while n:
    n &= n - 1
    bin_count += 1
print(bin_count)
flags = [1, 2, 4]
flags[1] |= 8
flags[0] <<= 5
print(flags)


class Set:
    def __init__(self, bits):
        self.bits = bits

    def __or__(self, other):
        return Set(self.bits | other.bits)

    def __and__(self, other):
        return Set(self.bits & other.bits)

    def __xor__(self, other):
        return Set(self.bits ^ other.bits)

    def __lshift__(self, n):
        return Set(self.bits << n)

    def __rrshift__(self, n):
        return n >> self.bits

    def __invert__(self):
        return Set(~self.bits)

    def __repr__(self):
        return f"Set({self.bits})"


s = Set(5)
s |= Set(2)
s.bits ^= 1
print(s, s & Set(3), s ^ Set(1), s << 2, 64 >> Set(3), ~s)


def popcount(x):
    total = 0
    while x > 0:
        total += x & 1
        x >>= 1
    return total


print([popcount(i) for i in range(16)])


def shift(a, b):
    return (a << b) >> b


print(shift(3, 5), shift(-3, 60))


