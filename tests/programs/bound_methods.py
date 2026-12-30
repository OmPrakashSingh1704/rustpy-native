class A:
    def m(self): return 1
    def n(self): return 2
a, b = A(), A()
print(a.m == a.m, a.m == b.m, a.m == a.n, a.m != a.m, a.m is a.m)
hs = [a.m, b.n]
print(a.m in hs, a.n in hs, hs.index(b.n))
hs.remove(a.m)
print(len(hs), A.m == A.m)
xs = [1]
print(xs.append == xs.append, [1].append == xs.append)
d = {a.m: 1, b.m: 2}
print(d[a.m], d[b.m])
