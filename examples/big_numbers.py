# The compiler sees that these numbers grow, and uses integers without a limit.
def factorial(n):
    return 1 if n == 0 else n * factorial(n - 1)


def fibonacci(n):
    a, b = 0, 1
    for _ in range(n):
        a, b = b, a + b
    return a


print(factorial(30))
print(fibonacci(200))
print(2 ** 200 % 1_000_000_007, len(str(3 ** 1000)))
