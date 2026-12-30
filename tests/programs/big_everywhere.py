# Any integer can grow beyond 64 bits.
def collatz(n):
    c = 0
    while n != 1:
        n = n // 2 if n % 2 == 0 else 3 * n + 1
        c += 1
    return c
print(collatz(27), max(collatz(i) for i in range(1, 300)))
x = 9223372036854775807
y = x + int("1")
print(y, -y, y * y)
v = [1, 2, 3]
print(v[1 + 1], sum(v) * 2**3, "a" * (1 + 2), v[0 + 1:2 + 1], list(range(1 + 1, 5 * 2)))
h = 0
for c in "hello world this is long":
    h = h * 131 + ord(c)
print(h)
print(int("99999999999999999999"), int(1e25), sum([x, x]), abs(-x - 1))
m = {}
for w in "a b a c b a".split():
    m[w] = m.get(w, 0) + 1
print(m, sorted(m.items(), key=lambda p: -p[1]))
grid = [[0] * 3 for _ in range(3)]
for i in range(3):
    for j in range(3):
        grid[i][j] = i * j + 1
print(grid, len(grid) * 2)
class A:
    n = 0
    def __init__(self): self.k = 1
    def grow(self): self.k = self.k * 10**6 + 1; return self
a = A()
for _ in range(5): a.grow()
print(a.k)
def power(b, e):
    if e == 0: return 1
    if e % 2: return b * power(b, e - 1)
    h = power(b, e // 2)
    return h * h
print(power(3, 100))
print(abs(-9223372036854775807 - 1), -(-x - 1), (-x - 1) // -1, divmod(-x - 1, 0 - 1))

# At the limits of 63 and 64 bits, where another way of storing numbers starts.
def edges(n: int) -> list[int]:
    return [n - 2, n - 1, n, n + 1, n + 2]
points = [e for p in [31, 32, 61, 62, 63, 64] for s in [1, -1] for e in edges(s * 2 ** p)] + edges(0)
total = 0
for a in points:
    for b in points:
        total = (total * 7 + (a + b) * 3 + (a - b) * 5 + a * b) % (10 ** 40 + 1)
        total += (a < b) + 2 * (a == b) + 4 * (a >= b) + (a & b) + (a | b) * 3 - (a ^ b)
        if b != 0:
            q, r = a // b, a % b
            if q * b + r != a or abs(r) >= abs(b) or divmod(a, b) != (q, r):
                print("wrong", a, b)
            total += q * 11 + r
    for n in [0, 1, 5, 31, 61, 62, 63, 64, 65]:
        total = total * 3 + (a >> n) - (a << n)
    if int(str(a)) != a or a.bit_length() > 65:
        print("wrong", a)
    total = total % (10 ** 40 + 1) + -a + abs(a)
print(total)
top = 9223372036854775807
print(sum(top for _ in range(3)), sum([top, top]), sum(x * x for x in range(5)), sum(v > 1 for v in [1, 2, 3]))
print(top + 1, top * -3, -(-top - 1), (-top - 1) // -1, 1 << 63, int(str(top)[:-1] + "8"), sum([top, 1]))
def count(limit):
    for i in range(limit):
        if i == 3:
            raise ValueError("stop")
        yield i * top
try:
    print(sum(v for v in count(9)))
except ValueError as e:
    print(e)
class Counter:
    def __init__(self, start: int = top):
        self.value = start
    def add(self, n: int) -> int:
        self.value += n
        return self.value
c = Counter()
print(c.add(1), c.add(top), Counter(5).add(1))
xs: list[int] = [top]
xs.append(xs[0] + 1)
seen = {top: "a", top + 1: "b"}
seen[len("abc")] = "c"
print(xs, seen, seen[xs[0] + 1], (top + 1) in seen, 3 in seen, sorted(xs, reverse=True), max(xs), min(1, xs[1]))
try:
    print(xs[c.value])
except IndexError as e:
    print("IndexError", e)
text = str(7 ** 60)
value = 0
for i in range(0, len(text), 5):
    value = value * 10 ** len(text[i:i + 5]) + int(text[i:i + 5])
print(value == 7 ** 60, f"{top + 1:,} {top + 1:x} {top + 1:>25}", "%d" % (top + 1), hash(5), round(2.5e20), float(top + 1))
print(round(15 * 10 ** 20, -21), round(12345, -2), round(c.value, -5), pow(3, 10 ** 20, 1000007), pow(3, -1, 11), pow(5, 3, -7), pow(top, 2, top - 1))
