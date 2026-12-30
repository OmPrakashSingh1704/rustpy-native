# try, except, else, finally, raise and assert.

def attempt(kind):
    items = [1, 2, 3]
    table = {"a": 1}
    try:
        if kind == 0:
            print(items[5])
        elif kind == 1:
            print(table["zz"])
        elif kind == 2:
            print(1 // (kind - 2))
        elif kind == 3:
            raise ValueError("bad " + str(kind))
        elif kind == 4:
            items.remove(9)
        elif kind == 5:
            raise RuntimeError
        else:
            print("fine")
    except (IndexError, KeyError) as e:
        print("lookup:", e, repr(e), type(e).__name__)
    except ZeroDivisionError:
        print("division")
    except ValueError as e:
        print("value:", e)
        print(f"{e} {e!r}")
    except Exception as e:
        print("other:", repr(e), str(e) == "")
    else:
        print("no error")
    finally:
        print("finally", kind)


for i in range(7):
    attempt(i)


def early(n):
    for i in range(10):
        try:
            if i == n:
                return "returned " + str(i)
            if i == 3:
                break
            if i % 2 == 0:
                continue
            print("odd", i)
        finally:
            print("cleanup", i)
    return "end"


print(early(1))
print(early(8))


def override():
    try:
        return "a" + str(1)
    finally:
        return "b" + str(2)


print(override())


def swallow(xs):
    while True:
        try:
            return xs[0] + "!"
        finally:
            break
    return "swallowed"


print(swallow(["x"]))
print(swallow(["x"][1:]))


def nested(n):
    out = []
    try:
        try:
            out.append("body")
            if n > 0:
                raise KeyError("k" + str(n))
            out.append("after")
        except KeyError as e:
            out.append("inner " + str(e))
            if n == 2:
                raise
            if n == 3:
                raise ValueError("new") from e
            if n == 4:
                raise TypeError("none") from None
        finally:
            out.append("inner finally")
        out.append("between")
    except KeyError as e:
        out.append("outer " + repr(e))
    except (ValueError, TypeError) as e:
        out.append("outer " + repr(e))
    return out


for i in range(5):
    print(nested(i))


# Errors in the middle of expressions, with temporary values around.
def text(i):
    if i > 1:
        raise ValueError("text " + str(i))
    return "t" + str(i)


def temporaries(i):
    d = {"k": ["v"]}
    try:
        print([text(0), text(i)], (text(1), text(i) + "x"), text(0) + text(i))
        print({text(0): text(1), text(1): text(i)})
        print([text(j) + "," for j in range(i + 1)])
        print({text(j): [text(j)] for j in range(i + 1)})
        print(max(text(0), text(i)), text(i) == text(0) or i > 5)
        d[text(i)] = [text(0)]
        d["k"][i] = text(0)
    except ValueError as e:
        print("caught", e)
    except IndexError as e:
        print("index", e)
    try:
        d["k"][5 - i] = "y" + text(0)
    except IndexError as e:
        print("store", e)
    try:
        print("a" + text(0), text(0) + text(i + 1), sep=text(0))
    except ValueError as e:
        print("caught", e)
    try:
        a, b = d["k"]
        print(a, b)
    except ValueError as e:
        print("unpack", e)


for i in range(4):
    temporaries(i)


def join(i):
    s = "s"
    try:
        s = s + text(0) + text(i)
        s += text(i)
        s = s + "." + text(i + 1)
    except ValueError:
        s += "?"
    return s


print([join(i) for i in range(3)])


class Box:
    def __init__(self, n):
        if n < 0:
            raise ValueError("negative")
        self.items = ["i" + str(n)]
        self.text = "text"

    def grow(self, i):
        self.text += self.items[i]
        self.items[i] += self.items[i + 1]


for n in [-1, 0]:
    try:
        box = Box(n)
        try:
            box.grow(0)
        except IndexError as e:
            print(box.text, box.items, e)
        box.grow(3)
    except (ValueError, IndexError) as e:
        print("box", e)
        print(type(e).__name__)


# Loops own what they go through.
def loops():
    for a in ["x" + str(i) for i in range(3)]:
        for k, v in {"p" + a: [a]}.items():
            try:
                for c in a + "!":
                    if c == "1":
                        raise KeyError(k)
                    if c == "2":
                        return v
            except KeyError as e:
                print("loop", e)
                continue
            print("done", a)
    return []


print(loops())


# Conversions, arithmetic and the message of each error.
def message(kind):
    zero = 0
    numbers = [1]
    try:
        if kind == 0:
            print(1 / zero)
        elif kind == 1:
            print(1.5 / zero)
        elif kind == 2:
            print(1.5 // zero)
        elif kind == 3:
            print(1.5 % zero)
        elif kind == 4:
            print(5 % zero)
        elif kind == 5:
            print("abc"[7])
        elif kind == 6:
            numbers.pop(4)
        elif kind == 7:
            del numbers[3]
        elif kind == 8:
            print(numbers.index(7))
        elif kind == 9:
            print(max([n for n in numbers if n > 5]))
        elif kind == 10:
            print("a b".split(""))
        elif kind == 11:
            print(int(1e308 * 10))
        elif kind == 12:
            a, b = numbers
        elif kind == 13:
            print(f"{kind:zz}")
        elif kind == 14:
            for i in range(0, 5, zero):
                pass
        elif kind == 15:
            print((1, 2)[kind])
    except ArithmeticError as e:
        print(kind, type(e).__name__, e)
    except Exception as e:
        print(kind, repr(e))


for i in range(15):
    message(i)


def check(n):
    assert n != 1, "one is not allowed: " + str(n)
    assert n != 2
    return n


for i in range(4):
    try:
        print(check(i))
    except AssertionError as e:
        print("assertion", repr(e), "[" + str(e) + "]")


# Variables that may not be assigned.
def unassigned(n):
    try:
        if n:
            raise ValueError
        x = "assigned"
    except ValueError:
        pass
    try:
        print(x)
    except NameError:
        print("no x")


unassigned(0)
unassigned(1)


def forever(n):
    if n < 0:
        return 0
    return forever(n + 1) + 1


try:
    print(forever(0))
except RecursionError as e:
    print(repr(e))

print(Exception("a", 1), repr(Exception("a", 1)), repr(Exception()), repr(KeyError(3)), KeyError("x"), KeyError())
errors = [ValueError("one"), KeyError("two")]
for error in errors:
    try:
        raise error
    except LookupError:
        print("lookup")
    except BaseException as e:
        print("base", e, e is error)
print(errors, isinstance(errors[0], ValueError), isinstance(errors[1], ArithmeticError))
try:
    raise SystemExit(3)
except SystemExit as e:
    print("exit", e)
except:
    print("not here")
try:
    try:
        raise OSError("disk")
    except:
        print("bare")
        raise
except OSError as e:
    print("again", e)


# Errors of the library, and deleted variables.
def library(kind):
    zero = 0
    try:
        if kind == 0:
            print(int("4x"), "never")
        elif kind == 1:
            print(float("x.5"))
        elif kind == 2:
            print(chr(-1) + "a")
        elif kind == 3:
            print(ord("ab"))
        elif kind == 4:
            print([1, 2][::zero], "ab"[::zero])
        elif kind == 5:
            first, *rest, last = [1]
        elif kind == 6:
            print("abc".index("z"))
        elif kind == 7:
            print("%d %d" % (1,))
        elif kind == 8:
            print("%(a)s" % {"b": 1})
        elif kind == 9:
            print("%d" % float("nan"))
        elif kind == 10:
            print(1 << (zero - 1), 1 >> zero)
        elif kind == 11:
            print(pow(2, -1, 4))
        elif kind == 12:
            print(round(float("inf")))
        elif kind == 13:
            print(divmod(1, zero))
        elif kind == 14:
            print("a".partition(""), "a".split("", 1))
        elif kind == 15:
            print("a".center(5, "ab"))
        elif kind == 16:
            print(8 >> (zero - 1))
        elif kind == 17:
            print("%d" % "x")
        elif kind == 18:
            print(input("prompt "))
    except Exception as e:
        print(kind, repr(e))


for i in range(19):
    library(i)


def deleted(n):
    x = "x" + str(n)
    y = "y" + str(n)
    try:
        if n > 0:
            del x
        if n > 1:
            raise ValueError("deleted")
        print(x)
    except ValueError as e:
        try:
            print(y, x)
        except NameError:
            print("no x", e)
        del y
    except NameError:
        print("gone")
    finally:
        try:
            print("finally", y, x)
        except UnboundLocalError as e:
            print("gone", isinstance(e, NameError))
    try:
        return y + x
    except NameError:
        return "nothing"


for i in range(3):
    print(deleted(i))


def handler_variable(n):
    for i in range(2):
        try:
            raise ValueError("v" + str(i))
        except ValueError as e:
            print(e)
            if n > 0:
                del e
            try:
                print(e)
            except NameError:
                print("no e")


handler_variable(0)
handler_variable(1)

z = 1
del z
try:
    print(z)
except UnboundLocalError:
    print("wrong")
except NameError:
    print("no z")
