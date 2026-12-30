# Decorators, with and without arguments.
def logged(f):
    def wrapper(*args, **kwargs):
        print("calling", f.__name__)
        result = f(*args, **kwargs)
        print("result", result)
        return result
    return wrapper


@logged
def add(a, b=1):
    return a + b


print(add(1, 2))
print(add(5))
print(add(5, b=6))


def repeat(times):
    print("repeat", times)

    def decorate(f):
        print("decorate", f.__name__)

        def wrapper(text):
            for i in range(times):
                f(text)
        return wrapper
    return decorate


@repeat(2)
def say(text):
    print("say", text)


say("hi")


@logged
@logged
def nested(x):
    return x


nested("n")


def memo(f):
    cache = {}

    def wrapper(n):
        if n not in cache:
            cache[n] = f(n)
        return cache[n]
    return wrapper


@memo
def fib(n):
    if n < 2:
        return n
    return fib(n - 1) + fib(n - 2)


print(fib(50))
registry = {}


def register(name):
    def keep(f):
        registry[name] = f
        return f
    return keep


@register("greet")
def greet(name):
    return "hello " + name


@register("bye")
def bye(name):
    return "bye " + name


for key in registry:
    print(key, registry[key]("Bob"))
print(greet("x"))


def outer():
    @logged
    def local(x):
        return x * 2
    return local(21)


print(outer())


class Counter:
    def __init__(self, f):
        self.f = f
        self.calls = 0

    def call(self, x):
        self.calls += 1
        return self.f(x)


@Counter
def half(x):
    return x // 2


print(half.call(10), half.call(9), half.calls)


@logged
def options(a, b=1, *rest, c=2, **more):
    return f"{a} {b} {rest} {c} {sorted(more)}"


print(options(1))
print(options(1, 5, 6, 7, c=8, d=9))
settings = {"b": 3, "d": 4}
print(options(1, **settings))


def changes(f):
    def wrapper(**kwargs):
        kwargs["b"] = 10
        return f(**kwargs)
    return wrapper


@changes
def pair(a, b):
    return a * b


print(pair(a=3), pair(a=2, b=5))


def spread(f):
    def wrapper(items):
        return f(*items)
    return wrapper


@spread
def three(a, b, c=0):
    return a + b * c


print(three([1, 2, 3]), three([1, 2]))
