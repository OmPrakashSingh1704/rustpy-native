from enum import Enum, IntEnum, StrEnum, auto
class L(IntEnum):
    A = 1
    B = 2
class C(Enum):
    X = 1
    Y = "y"
class S(StrEnum):
    P = "p"
    Q = "q"
xs = [1, 2]
def ident(x): return x

print(2 in [L.A, L.B])
print(L.A in [1, 3], L.A in xs)
print({1: "a"}[L.A])
print({L.A: "a"}[1])
print({1: "a", L.B: "b"}[2])
print([L.A, 2, L.B].count(2))
print(L.A in {1, 5})
print((L.A, 2) == (1, 2))
print([L.A] == [1])
print(1 == L.A, 3 != L.A, 3 > L.A, 1.0 == L.A)
print("ab"[L.A], xs[L.A])
print(S.P in ["p"], "p" == S.P, {"p": 1}[S.P])
print(L(1) == C(1), C.X == 1, C("y"))
print("y" in [c.value for c in C], [c for c in C if c is not C.X])
print(C.__members__)
print(list(C.__members__), C.__members__["X"], [n for n, m in C.__members__.items()])
print(C.__name__, C)
print(sorted(C, key=lambda c: c.name), max(L, key=lambda l: -l))
print(L.A if L.A else 0, bool(C.X), not L.A)
print(f"{L.A:>3}|{C.X:>6}|{S.P!s}|{L.A!r}", "{}".format(C.X), format(L.A, "03d"))
print(isinstance(C.X, L), isinstance(L.A, (int, str)), type(L.A) is L, type(L.A) is int)
print(xs[L.A:L.B], [0] * L.B, "a" * L.B, chr(L.A + 64), bin(L.B), str(L.B).zfill(3))
for i in range(L.A, L.B + 1): print(i)
print(1 in C, 7 in C, C.X in C, C.X not in C)
print("-".join(S), S.P.upper(), sum(L), sum([L.B, L.B]))
