# Causes, classes in variables, and raising what is being handled.


class Low(Exception):
    pass


class High(Exception):
    pass


def chain(kind):
    try:
        try:
            raise Low("low")
        except Low as low:
            if kind == 0:
                raise High("high") from low
            if kind == 1:
                raise High("high") from None
            if kind == 2:
                raise High("high") from ValueError
            if kind == 3:
                raise High("high") from KeyError("k" + str(kind))
            if kind == 4:
                causes = [low, Low("other")]
                raise High("high") from causes[1]
            if kind == 5:
                raise low from low
            raise High("high")
    except (Low, High) as e:
        print(kind, repr(e), repr(e.__cause__), repr(e.__context__))
        return e


for kind in range(7):
    chain(kind)
last = chain(0)
print(type(last.__cause__).__name__, last.__cause__.__cause__)
last.__cause__ = None
print(last.__cause__)

# Classes that are values
LOOKUP = (IndexError, KeyError)
MORE = LOOKUP + (ZeroDivisionError,)


def protected(action, handled):
    try:
        try:
            if action == 0:
                return [1][3]
            if action == 1:
                return {"a": 1}["b"]
            if action == 2:
                return 1 // (action - 2)
            raise Low("in the end")
        except handled as e:
            return "inner " + repr(e)
    except Exception as e:
        return "outer " + repr(e)


for action in range(4):
    print(protected(action, LOOKUP), "|", protected(action, MORE), "|", protected(action, Low))
    print(protected(action, ()), "|", protected(action, Exception))
    try:
        protected(action, LOOKUP)
        {"x": 1}[str(action)]
    except LOOKUP as e:
        print(repr(e))

chosen = ValueError
for i in range(3):
    try:
        try:
            if i == 1:
                raise KeyError(i)
            raise ValueError(i)
        except chosen as e:
            print("chosen", repr(e))
    except LookupError as e:
        print("other", repr(e))
    chosen = KeyError if i == 0 else ValueError
classes = [TypeError, ValueError]
classes.append(Low)
for error in [Low("x"), KeyError("y")]:
    try:
        raise error
    except tuple(classes) as e:
        print("one of", len(classes), repr(e))
    except (OSError, LookupError) as e:
        print("mixed", repr(e))


def suppressed(*kinds):
    try:
        raise Low("suppressed")
    except kinds:
        return True
    except Low:
        return False


print(suppressed(Low, High), suppressed(High), suppressed())


def order(text):
    print("evaluated", text)
    return KeyError


try:
    raise ValueError("first")
except order("a"):
    print("never")
except ValueError:
    print("found")
except order("b"):
    print("never")

# raise in a function


def again():
    raise


def describe(prefix):
    try:
        raise
    except Low as e:
        return prefix + str(e)
    except RuntimeError as e:
        return prefix + "nothing: " + str(e)


print(describe("before "))
try:
    try:
        raise Low("deep")
    except Low:
        print(describe("inside "))
        try:
            raise High("inner")
        except High:
            pass
        again()
except Low as e:
    print("again", e)
print(describe("after "))


def cleanup():
    try:
        raise Low("from the body")
    finally:
        print(describe("finally "))


try:
    cleanup()
except Low as e:
    print(e)
print(describe("after "))


class Manager:
    def __enter__(self):
        return self

    def __exit__(self, kind, error, trace):
        print(describe("exit "))
        return True


with Manager():
    raise Low("in with")
with Manager():
    pass
for i in range(3):
    try:
        raise Low(str(i))
    except Low:
        if i == 0:
            continue
        if i == 1:
            break
print(describe("loop "))


def generate():
    try:
        raise Low("generator")
    except Low:
        yield describe("in ")
        yield describe("still in ")
    yield describe("past ")


gen = generate()
print(next(gen))
print(describe("outside "))
try:
    raise Low("caller")
except Low:
    print(describe("caller "))
    print(next(gen))
    print(describe("caller "))
    print(next(gen))
print(describe("end "))
half = generate()
print(next(half))
del half
print(describe("end "))


def returns():
    try:
        raise Low("left")
    except Low:
        return describe("return ")


print(returns(), describe("end "))


class Broken:
    def __str__(self):
        raise ValueError("no text")


for i in range(2):
    try:
        print(i, str(ValueError(Broken())) == "")
    except ValueError as e:
        print("failed", e)
