# Nested functions, captured variables, nonlocal and lambda.
def make_counter(start):
    count = start

    def step(by=1):
        nonlocal count
        count += by
        return count

    return step


a = make_counter(10)
b = make_counter(100)
print(a(), a(), b(), a(5), b(by=7))


def make_account(name):
    history = []
    balance = 0

    def deposit(amount):
        nonlocal balance
        balance = balance + amount
        history.append(f"{name} +{amount}")

    def show():
        return f"{name}: {balance} {history}"

    return deposit, show


deposit, show = make_account("Ann")
deposit(5)
deposit(20)
print(show())


def adders():
    return [lambda x: x + n for n in range(3)]


print([f(10) for f in adders()])


def bound_adders():
    out = []
    for n in range(3):
        out.append(lambda x, n=n: x + n)
    return out


print([f(10) for f in bound_adders()])


def outer(n):
    def fact(k):
        return 1 if k <= 1 else k * fact(k - 1)

    def is_even(k):
        return True if k == 0 else is_odd(k - 1)

    def is_odd(k):
        return False if k == 0 else is_even(k - 1)

    return fact(n), is_even(n), is_odd(n)


print(outer(5), outer(10))


def deep(x):
    def middle(y):
        def inner(z):
            nonlocal x
            x = x + 1
            return f"{x} {y} {z}"
        return inner
    return middle


g = deep(1)("s")
print(g(2.5))
print(g(3.5))


def swap(text):
    def change(new):
        nonlocal text
        old = text
        text = new + "!"
        return old
    return change


s = swap("one")
print(s("two"), s("three"), s("four"))

square = lambda v: v * v
add = lambda a, b=10, *rest, scale=1: (a + b + sum(rest)) * scale
print(square(7), square(1.5), add(1), add(1, 2), add(1, 2, 3, 4), add(1, scale=3))
print((lambda: "called")())
print((lambda x: x * 2)(4))


def late():
    def use():
        return value
    value = "assigned later"
    return use()


print(late())


def shadow(items):
    total = 0
    def visit(item):
        nonlocal total
        if isinstance(item, int):
            total += item
    for item in items:
        visit(item)
    return total


print(shadow([1, 2, 3]))
