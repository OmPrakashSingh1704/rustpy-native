def f(n):
    class A:
        def get(self): return n
        def sub(self): return [n * k for k in range(2)], (lambda: n + 1)()
    a = A()
    n += 1
    print(a.get(), a.sub())
    for n in range(3): pass
    print(a.get())
    n, m = 7, 8
    print(a.get(), m, [n for n in range(3)], a.get())
    def inner(n): return n * 2
    print(inner(5), a.get())
    def other():
        n = 50
        return n
    print(other(), a.get())
    return a
a, b = f(1), f(2)
print(a.get(), b.get())
def f():
    with_x = None
    total = 0
    class Acc:
        def add(self, v):
            nonlocal total
            total += v
            return self
        def __enter__(self): return self
        def __exit__(self, *a): nonlocal total; total *= 2
    with Acc() as acc:
        acc.add(2).add(3)
    print(total)
    def reset():
        nonlocal total
        total = 0
    reset()
    acc.add(1)
    print(f"{total=} {total:>3}")
    handlers = {"t": lambda: total}
    total = 9
    print(handlers["t"](), acc.add(1) is acc, total)
f()
def rec(n):
    class N:
        def v(self): return n
    o = N()
    if n: rec(n - 1)
    n = n * 10
    print(o.v())
rec(2)
