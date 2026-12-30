def outer(k):
    def f(a, b=k * 2, c=[k]):
        return a, b, c
    args = [1]
    opts = {"a": 5}
    print(f(*args), f(**opts))
    args.append(7)
    print(f(*args))
outer(3)
def deco(fn):
    def w(*a, **k): return fn(*a, **k)
    return w
def plain(fn): return fn
n = 4
@plain
def g(a, b=n + 1): return a + b
xs = [1]
print(g(*xs), g(**{"a": 2}))
@deco
def h(a, b=n + 1): return a + b
print(h(*xs), h(1, b=3))
