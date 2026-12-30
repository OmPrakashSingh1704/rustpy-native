fs = {"r": range, "e": enumerate}
r = range
print(list(r(3)), [x for x in r(1, 4)])
for i in r(2): print(i)

e = enumerate
print(list(e("ab")), list(e([1, 2], 5)))
z = zip
print(list(z([1, 2], "ab")))
rv = reversed
print(list(rv([1, 2, 3])))
def apply(f, *a): return list(f(*a))
print(apply(zip, [1], [2]), apply(reversed, [1, 2]), apply(enumerate, "x"))

m = map
print(list(m(str, [1, 2])))
fl = filter
print(list(fl(lambda x: x > 1, [1, 2, 3])))
def use(f, g, xs): return list(f(g, xs))
print(use(map, abs, [-1]), use(filter, bool, [0, 1]))
print(list(map(reversed, [[1, 2], [3, 4]]))[0].__next__() if False else [list(x) for x in map(reversed, [[1, 2], [3, 4]])])
print([list(x) for x in map(range, [1, 2])], [list(t) for t in map(zip, [[1, 2]], ["ab"])])

class A: pass
check = isinstance
print(check(1, int), check("a", int), check(A(), A))
def only(xs, f): return [x for x in xs if f(x, int)]
print(only([1, 2], isinstance))
print(list(map(isinstance, [1, 2], [int, str])))

def total(f, xs):
    return sum(f(x) for x in xs)
pipeline = [map, filter]
print([list(p(lambda x: x > 1, [1, 2, 3])) for p in pipeline])
def go(it, *a):
    for x in it(*a): print(x, end=" ")
    print()
go(range, 3); go(enumerate, "ab"); go(zip, [1, 2], [3, 4]); go(reversed, [1, 2]); go(range, 1, 6, 2)
print(list(map(range, [1, 2, 3])), list(map(len, map(range, range(4)))))
make = iter
it = make([1, 2])
n = next
print(n(it), n(it), n(it, "end"))
print(enumerate, zip, isinstance, map)
class P:
    def __init__(self): self.f = range
    def go(self): return list(self.f(2))
print(P().go())
class S:
    def on(self, cb): self.cb = cb; return self
    def fire(self): return self.cb()
    def hit(self): return "hit"
    def __eq__(self, o): return True
    def __hash__(self): return 1
s, t = S(), S()
s.on(t.hit)
print(s.fire(), s.cb == t.hit, s.cb == s.hit, {s.hit, s.hit, t.hit} == {t.hit, s.hit}, s.hit != s.hit)
def outer(k):
    def f(a, b=k, *c, d=[k], **e): return a, b, c, d, e
    xs, kw = [1, 2, 3], {"d": [9], "z": 1}
    return f(*xs), f(0, **kw), f(*xs[:1])
print(outer(5)[0], outer(6)[2])
def d():
    x = [1]
    def rm():
        nonlocal x
        del x
    def get(): return x
    print(get())
    rm()
    try: get()
    except NameError: print("gone")
    x = [2]
    print(get(), x)
d()
def p(q):
    def rm():
        nonlocal q
        del q
    rm()
    try: return q
    except NameError: return "gone"
print(p(1))
