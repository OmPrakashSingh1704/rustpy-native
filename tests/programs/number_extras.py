# Powers with a negated exponent, sums with a start, numbers in a range.


def scale(x, digits):
    return x * 10 ** -digits


for k in [0, 1, 3, -2]:
    print(2 ** -k, scale(5, k), 1.5 ** -k)
try:
    n = 1
    print(0 ** -n)
except ZeroDivisionError as error:
    print("ZeroDivisionError")

xs: list[float] = []
print(sum(xs, 5), sum([1, 2], 5), sum([1.5], 2), sum([2], 1.5), sum((1, 2, 3), start=10))
print(sum([0.1] * 10, 0.1), sum((x * x for x in range(5)), 100), sum([2 ** 70], 2 ** 70))
print(sum([[1], [2, 3]], []), sum([1j, 2j], 3j), sum([True, True], 1))


class Vector:
    def __init__(self, x, y):
        self.x = x
        self.y = y

    def __add__(self, other):
        return Vector(self.x + other.x, self.y + other.y)


total = sum([Vector(1, 2), Vector(3, 4)], Vector(10, 20))
print(total.x, total.y)
try:
    print(sum(["a", "b"], ""))
except TypeError as error:
    print(error)

for x in [0, 3, 9, 10, -1]:
    print(x in range(10), x in range(1, 10, 2), x in range(9, -1, -3), x not in range(5), end="; ")
print()
print(2.0 in range(3), 2.5 in range(3), True in range(2), 10 ** 20 in range(10 ** 21), 2 ** 70 in range(5))
print("a" in range(3), None in range(3), 3 in range(0), -4 in range(-10, 0, 3))
try:
    print(1 in range(0, 5, 0))
except ValueError as error:
    print(error)

print(complex(real=1, imag=2), complex(imag=3.5), complex(4, imag=1), complex(real=2.5))
for z in [(1 + 2j) ** 2.5, 1j ** 101, (3 - 1j) ** 0.5, (0.5 + 2j) ** (1 - 3j), (2 + 1j) ** 200]:
    # The last digits depend on the system.
    print(f"{z.real:.12g} {z.imag:.12g}")

n = float("nan")
a = [n, 1.0]
b = a
print(a == b, a != b, [float("nan")] == [float("nan")], [a] == [b])


def own(sum):
    return sum(1, 2)


print(own(lambda a, b: a * 10 + b))
