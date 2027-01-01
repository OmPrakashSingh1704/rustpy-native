# Numbers are written directly into the text, for most formats.
numbers = [0, 1, -1, 9, 10, -10, 99, 100, 12345, -98765, 2**31, 2**53, 2**62 - 1, -2**62, 2**63 - 1, -2**63]
for n in numbers:
    print(f"{n:d}|{n:5d}|{n:05d}|{n:+d}|{n: d}|{n:+08d}|{n: 08d}|{n:>12}|{n:*>12}|{n:x=+12d}|{n:<7}|{n:^9d}|{n:25}|{n:0>3}")
print(f"{7:64d}|{7:65d}|{-7:064d}|{-7:065d}|{7:é>5}|{True:3d}|{7:_=5}|{7:,}|{7:#5d}")

floats = [0.0, -0.0, 0.5, 1.5, 2.5, -2.5, 0.125, 0.05, 0.005, 1.005, 99.995, -0.001, 1e-9, 123456.789, 1e15, 2.0**62, 1e22, 1e300, float("inf"), float("-inf"), float("nan")]
for x in floats:
    print(f"{x:f}|{x:.0f}|{x:.1f}|{x:.2f}|{x:.10f}|{x:.11f}|{x:8.2f}|{x:08.2f}|{x:+.1f}|{x: .1f}|{x:+09.1f}|{x:*>9.1f}|{x:x=+9.1f}|{x:<9.1f}|{x:z.1f}|{x:#.0f}|{x:F}")

# Products of a large and a small integer.
for big in [2**64, 2**127 - 1, 2**128, -2**128, 10**40, -(10**200), (2**64 - 1) << 64, 2**192 - 1]:
    for small in [0, 1, -1, 2, -3, 10, 2**32, 2**62 - 1, -2**62]:
        x, y = big * small, small * big
        print(x == y, x, hash(x) == hash(y), x - big * (small - 1) == big)

# Sets of small and large integers, also with places of removed items.
a, b = {1, 2, 3, 2**70, -5}, {3, 4, 2**70, 2**71, -5}
print(len(a | b), sorted(a | b), sorted(b | a), a | b == b | a, sorted(a | a))
a |= b
a |= a
print(sorted(a), len(a))
c = set(range(50))
for i in range(0, 50, 3):
    c.discard(i)
c |= set(range(40, 90))
c.update({-1, -2, 7, 2**65})
print(len(c), sorted(c), all(i in c for i in range(50, 90)), 3 in c)
for i in range(300):
    c |= {i * 7, i * 7 + 1, 5}
print(len(c), sum(c) % 1000003)
