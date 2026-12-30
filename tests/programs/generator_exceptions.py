# Exceptions in and around generators, and code that runs when they are closed.


def guarded(name):
    print("open", name)
    try:
        for i in range(3):
            yield f"{name}{i}"
    finally:
        print("close", name)


for item in guarded("a"):
    print(item)
    if item == "a1":
        break
print("after break")

g = guarded("b")
print(next(g))
g.close()
g.close()
print(next(g, "ended"))

never = guarded("never")
del never


def catching():
    while True:
        try:
            yield "ready"
        except ValueError as e:
            print("caught", e)
        except KeyError:
            print("key error")
            return


c = catching()
print(next(c))
print(c.throw(ValueError("one")))
print(c.throw(ValueError("two")))
try:
    c.throw(KeyError("k"))
except StopIteration:
    print("stopped")

try:
    guarded("x").throw(RuntimeError("before the start"))
except RuntimeError as e:
    print("raised", e)


def failing(n):
    yield 1
    yield 10 // n


try:
    for x in failing(0):
        print(x)
except ZeroDivisionError as e:
    print("error:", e)

f = failing(0)
next(f)
for _ in range(2):
    try:
        next(f)
    except ZeroDivisionError:
        print("division")
    except StopIteration:
        print("no more")


def bad():
    yield 1
    raise StopIteration


try:
    print(list(bad()))
except RuntimeError as e:
    print(e)


def through():
    try:
        yield from guarded("inner")
    except ValueError as e:
        print("outer got", e)
        yield "recovered"


t = through()
print(next(t))
print(t.throw(ValueError("in")))
t.close()

t = through()
next(t)
t.close()
print("closed both")


class Manager:
    def __init__(self, name):
        self.name = name

    def __enter__(self):
        print("enter", self.name)
        return self

    def __exit__(self, kind, value, trace):
        print("exit", self.name, kind is None)
        return False


def managed(n):
    with Manager("m" + str(n)) as m:
        for i in range(n):
            yield m.name + str(i)


print(list(managed(2)))
m = managed(3)
print(next(m))
m.close()
try:
    for label in managed(2):
        raise ValueError("in the loop")
except ValueError as e:
    print(e)


def reraising():
    try:
        raise ValueError("first")
    except ValueError:
        yield "handling"
        raise


r = reraising()
print(next(r))
try:
    next(r)
except ValueError as e:
    print("again", e)


def stubborn():
    try:
        yield 1
    except GeneratorExit:
        print("told to exit")
        yield 2


s = stubborn()
next(s)
try:
    s.close()
except RuntimeError as e:
    print(e)
s.close()


def finishing():
    try:
        yield 1
    finally:
        raise KeyError("from finally")


k = finishing()
next(k)
try:
    k.close()
except KeyError as e:
    print("close raised", e)


def itself():
    yield 1
    yield next(running)


running = itself()
next(running)
try:
    next(running)
except ValueError as e:
    print(e)

fresh = guarded("s")
try:
    fresh.send(1)
except TypeError as e:
    print(e)


def deep(n):
    if n == 0:
        yield "bottom"
        raise ValueError("from below")
    text = "level" + str(n)
    try:
        yield from deep(n - 1)
    finally:
        if n % 10 == 0:
            print(text)


try:
    for label in deep(30):
        print(label)
except ValueError as e:
    print(e)


def endless(n):
    yield from endless(n + 1)


try:
    for x in endless(0):
        pass
except RecursionError:
    print("too deep")


def in_finally():
    for i in range(5):
        for item in guarded("f" + str(i)):
            return item
    return "none"


print(in_finally())


w = (x for x in [3, 1, 0, 2])
try:
    print([6 // x for x in w])
except ZeroDivisionError:
    print("rest", list(w))

try:
    a = iter([1])
    next(a)
    next(a)
except StopIteration as e:
    print("end", e, type(e).__name__)
