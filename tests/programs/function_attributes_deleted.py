def f(a): return a
f.calls = 0
f.calls += 1
print(f.__dict__)
print(f.__dict__)
f.name = "x"
print(f.__dict__, sorted(f.__dict__))
del f.calls
print(hasattr(f, "ca" + "lls"), f.__dict__)
try: del f.calls
except AttributeError as e: print(e)
def make():
    def inner(): return inner.n
    inner.n = 2
    return inner
g = make()
print(g(), g.__dict__)
print(len.__name__, print.__name__, str.__name__, "a".upper.__name__, [].append.__name__)
class A:
    def m(self): "doc"; return 1
a = A()
print(a.m.__name__, A.m.__name__, a.m.__doc__, a.m.__self__ is a, a.m.__func__(a))
def plain(): pass
plain.x = 1
print(plain.x)
del plain.x
try:
    print(plain.x)
except AttributeError as e:
    print(e)
plain.y = 3
print(plain.__dict__)
