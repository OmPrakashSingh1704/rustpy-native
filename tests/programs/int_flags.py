# intflag
from enum import IntFlag, auto
import enum
class P(IntFlag):
    X=1; W=2; R=4; RW=6
for v in (P.R, P.R|P.W, P.R|8, P(8), P(12), P(0), ~P.R, ~P(0), P.R&4, P.R^5, P.RW, 8|P.R, 1&P.R, P['R'], P(-1), P(-5), (P.R|8)&~P.R, P(20), P(7), P(15), ~P(8), ~P(7), P.R|True, P(14)): print(repr(v), str(v), v.value, f"{v:03d}", bool(v), list(v), len(v))
print(P.R==4, 4==P.R, P.R+1, P.R in P.RW, isinstance(P.R,int), P.R.name, (P.R|P.X).name, int(P.R), P.R<5, hash(P.R)==hash(4), P.R<<1, [1,2,3,4,5][P.R], P.X-P.R, -P.R, {P.R:1}[4], sum([P.R,P.W]), P.R in [4], P.R is P(4), (P.R|P.W) is P.RW, max(P), 3 in P, 8 in P, list(P), P.__members__["RW"])
class Q(enum.IntFlag):
    A = auto(); B = auto(); C = auto()
print(list(Q), Q.A | Q.C, repr(Q.A | Q.C), Q(3)); x = Q.A; x |= Q.B; print(repr(x), x & Q.B, x == 3)
if x & Q.C: print("no")
import re; print(re.I | re.M == re.M | re.I)

# calls
from enum import Enum, IntEnum, Flag, StrEnum
import enum
Color = Enum("Color", "RED GREEN BLUE"); print(list(Color), Color.RED, Color(2), Color["BLUE"])
Num = IntEnum("Num", ["ONE", "TWO"], start=5); print(list(Num), Num.TWO + 1)
S = enum.StrEnum("S", "Aa, Bb"); print(list(S)); F = Flag("F", "X Y Z"); print(list(F), F.X | F.Z); D = Enum("D", {"A": "a", "B": "b"}); print(list(D)); T = Enum("T", [("P", 1), ("Q", 2)]); print(T.Q.value, T(1))
