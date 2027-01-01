from contextlib import nullcontext, closing
class T:
    def close(self): print("closed")
with nullcontext(5) as x: print(x)
with nullcontext(): print("in")
with closing(T()) as t: print("t")
from contextlib import suppress
with suppress(ValueError): int("x")
with suppress(KeyError, ZeroDivisionError): print(1 // 0)
try:
    with suppress(KeyError): int("x")
except ValueError as e: print(e)
with suppress(OSError): print("fine")
with suppress(): print("none")
s = suppress(LookupError)
for i in range(3):
    with s: print([1, 2][i])
class Mine(ValueError): pass
with suppress(OSError, ValueError, KeyError): raise Mine("m")
def f(n):
    with suppress(ZeroDivisionError):
        return 1 // n
    return -1
print(f(0), f(1))
from contextlib import contextmanager
@contextmanager
def tag(name):
    print("<", name)
    try: yield name * 2
    finally: print(">", name)
with tag("a") as x: print(x)
try:
    with tag("b"): raise ValueError("inside")
except ValueError as e: print("got", e)
@contextmanager
def quiet():
    try: yield
    except ValueError as e: print("quiet", e)
with quiet(): raise ValueError("x")
print("end")
@contextmanager
def broken(kind):
    if kind == 1: return
    try:
        yield kind
    except KeyError:
        if kind == 3: raise ValueError("other")
        if kind == 4: yield 5
    if kind == 2: yield 6
for kind, fail in [(1, False), (2, False), (3, True), (4, True), (5, True), (6, False)]:
    try:
        with broken(kind) as v:
            print("body", v)
            if fail: raise KeyError(kind)
        print("after", kind)
    except (RuntimeError, ValueError) as e: print(type(e).__name__, e)
@contextmanager
def stop():
    yield
try:
    with stop(): raise StopIteration("s")
except StopIteration as e: print("stop", e)
except RuntimeError as e: print("runtime", e)
def nested():
    with tag("o") as a, tag("i") as b: return a + b
print(nested())
for i in range(3):
    with tag(str(i)):
        if i == 1: continue
        if i == 2: break
