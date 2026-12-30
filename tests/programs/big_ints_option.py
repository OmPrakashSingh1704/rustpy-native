# Runs with the option --big-ints.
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
