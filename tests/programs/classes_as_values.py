class A: pass
class B(A): pass
class C: pass
kinds = [A, B, C]
print([issubclass(k, A) for k in kinds], [issubclass(k, (B, C)) for k in kinds])
make = type
print(make(B()).__name__, make(A()) is A, type)
def same(x, y, key=type): return key(x) is key(y)
print(same(A(), A()), same(A(), B()))
names = {k: k.__name__ for k in map(type, [A(), B(), C()])}
print(sorted(names.values()))
class A: pass
class B(A): pass
f = issubclass
print(f(B, A))
def sub(c, d): return issubclass(c, d)
print(sub(A, B), sub(B, A))
