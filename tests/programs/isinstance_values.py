class A:
    def __init__(self, v): self.v = v
class B(A): pass
class Z:
    def __init__(self): self.z = 1
def kind(x):
    if isinstance(x, A): return x.v
    elif isinstance(x, Z): return x.z
    elif isinstance(x, str): return x.upper()
    elif isinstance(x, (list, tuple)): return len(x)
    return x + 1
print(kind(A(1)), kind(B(2)), kind(Z()), kind("a"), kind([1]), kind(3), kind(2.5))
def none(x):
    if isinstance(x, A): return 1
    return x + 1
def pick(b):
    if b: return A(1)
    return None
try:
    print(none(pick(False)))
except TypeError as e: print(e)
def g(x):
    if not isinstance(x, A):
        x = A(x)
    return x.v
print(g(5), g(A(6)))
KINDS = (int, str)
print(isinstance(3, KINDS), isinstance(2.5, KINDS))
table = {"i": int, "s": str, "a": A}
print([isinstance(4, table[k]) for k in table], isinstance(B(1), table["a"]))
def check(x, *types): return [isinstance(x, t) for t in types]
print(check(1, int, str, bool), check(B(1), A, B))
def h(x):
    if isinstance(x, A):
        return "A"
    for c in x:
        print(c)
    return len(x)
print(h(A(1)), h("ab"))

x=A(2)
cs=[A]
for c in cs: print(isinstance(x,c))
