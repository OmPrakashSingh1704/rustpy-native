"""Functions, recursion, globals and specialization."""
counter = 0
factor = 1.5

def add(a, b):
    return a + b

def fact(n: int) -> int:
    if n <= 1:
        return 1
    return n * fact(n - 1)

def fib(n):
    return n if n < 2 else fib(n - 1) + fib(n - 2)

def is_even(n):
    if n == 0:
        return True
    return is_odd(n - 1)

def is_odd(n):
    if n == 0:
        return False
    return is_even(n - 1)

def bump(by):
    global counter
    counter += by
    if counter > 5:
        return
    print("counter", counter)

def scaled(x):
    return x * factor

def collatz(n):
    steps = 0
    while n != 1:
        n = n // 2 if n % 2 == 0 else 3 * n + 1
        steps += 1
    return steps

def first_factor(n):
    d = 2
    while True:
        if n % d == 0:
            return d
        d += 1

def many(a, b, c, d, e, f, g, h):
    return a + b * 2 + c * 3 + d * 4 + e * 5 + f * 6 + g * 7 + h * 8

def mixed(a, b, flag, s, c):
    print(a, b, flag, s, c)

def depth(n):
    return 0 if n == 0 else 1 + depth(n - 1)

def make_global():
    global created
    created = "made"

def shadow(counter):
    counter = counter + 100
    return counter

print(add(10, 20), add("hello, ", "world"), add(1, 2.5), add(True, True))
print(fact(20), fib(20), is_even(101), is_odd(101))
bump(2)
bump(3)
print(bump(4))
print(counter, scaled(2), collatz(27), first_factor(91))
factor = 2.5
print(scaled(2), shadow(1), counter)
print(many(1, 2, 3, 4, 5, 6, 7, 8), many(1.5, 2, 3, 4, 5, 6, 7, 8))
mixed(1, 2.5, True, "text", None)
mixed(2.5, "x", False, 7, 1.0)
print(depth(900))
make_global()
print(created)
if __name__ == "__main__":
    print("main")
