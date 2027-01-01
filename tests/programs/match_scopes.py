# Names, loops, generators and where match can be written.
import asyncio

# scopes
count = 0
def g():
    global count
    match count:
        case 0: count += 1; return "zero"
        case n: count = n + 1; return f"n{n}"
print(g(), g(), g(), count)
def outer(v):
    total = 0
    def add(x):
        nonlocal total
        match x:
            case [a, b]: total += a * b
            case {"k": total}: pass
            case int(n): total += n
        return lambda: total
    for i in v: h = add(i)
    return h(), total
print(outer([[1, 2], 3, {"k": 50}, 4]))
def clo(x):
    match x:
        case [a, *rest]:
            return [lambda: a + len(rest), lambda: rest]
        case a:
            return [lambda: a]
print([h() for h in clo([5, 1, 2])], [h() for h in clo(3)])
# generators
def tokens(items):
    for item in items:
        match item:
            case int(n) | float(n): yield n * 2
            case [x, y]:
                yield x
                yield y
            case str(s) if (yield "ask"): yield s
            case "stop": return
            case _: yield "skip"
gen = tokens([1, [2, 3], "q", 2.5, "stop", 9])
print(next(gen), next(gen), next(gen), next(gen), gen.send(True), next(gen), next(gen), list(gen))
async def same(x):
    await asyncio.sleep(0)
    return x
async def co(x):
    match await same(x):
        case {"v": v}: return v
        case v: return [v]
print(asyncio.run(co({"v": 4})), asyncio.run(co(6)))
# loops
def scan(rows):
    out = []
    for row in rows:
        match row:
            case []: continue
            case ["end"]: break
            case [x]: out.append(x)
            case [x, *ys]:
                match ys:
                    case [y]: out.append(x + y)
                    case _: out.extend(ys)
    else:
        out.append("done")
    return out
print(scan([["a"], [], ["b", "c"], ["d", "e", "f"]]), scan([["a"], ["end"], ["z"]]))
# names keep values after a failed guard, and are unset after a failed pattern
def keep(x):
    a = "old"
    match x:
        case [a, 1]: return a
        case [a, 2] if a > 5: return a
        case _: return a
print(keep([9, 1]), keep([3, 2]), keep([9, 3]), keep([9, 2]))
class A:
    def __init__(self): self.__x = 3; self._y = 4; self.log = []
    @property
    def p(self):
        self.log.append("p"); return 1
    @property
    def q(self):
        self.log.append("q"); return 2
    def t(self):
        match self:
            case A(_y=y): return y
a = A()
match a:
    case A(p=2, q=_): print("no")
    case A(q=_, p=1): print("yes")
print(a.log, a.t())
x = 5 if count else "s"
match x:
    case int(): print(x + 1)
    case str(): print(x.upper())
def calls():
    print("evaluated"); return 3
match calls():
    case 1: print(1)
    case 2: print(2)
    case y: print(y)
match calls():
    case _: pass
match 1, calls(), *[4]:
    case [a1, b1, c1]: print(a1, b1, c1)
match [*"ab"]:
    case ["a", z]: print(z)
match -5:
    case -5: print("neg")
match (5):
    case (5): print("five")
match [1, 2, 3][1:]:
    case [2, 3]: print("slice")
match x := 7:
    case 7: print(x)
match not x:
    case False: print("false")
match lambda: 3:
    case h: print(h())
match {"a": 1}:
    case {"a": 1 as one}: print(one)
match 1, 2:
    case 1, *r: print(r)
match (1, 2):
    case t: print(t)
match 1, "a":
    case (int() as i, s) as t: print(i, s, t)
