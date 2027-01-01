# Side effects of guards, class bodies, and subjects that change.
state = 1
def bump():
    global state
    state = 2
    return False
def f():
    match state:
        case 1 if bump(): return "a"
        case 2: return "wrong"
        case 1: return "right"
print(f())
x = 1
def change():
    globals_x[0] += 1
    return False
globals_x = [1]
match globals_x[0]:
    case 1 if change(): print("a")
    case 2: print("wrong")
    case 1: print("right")
class K:
    kind = 2
    match kind:
        case 1: label = "one"
        case n: label = f"other {n}"
print(K().label)
class Box:
    def __init__(self, v): self.v = v
    def run(self):
        match self:
            case Box(v=[first, *_]) if first: return first
            case Box(v=str(s)): return s
            case self: return None
    def attr(self):
        match self.v:
            case int(n) if (self := n): return self
            case other: return [other]
print(Box([3]).run(), Box("s").run(), Box([0]).run(), Box(3).attr(), Box("q").attr())
def grow(n):
    buf = ""
    for i in range(n):
        match buf:
            case str() if len(buf) > 10**9: pass
            case _: buf += "ab"
    return len(buf)
print(grow(200000))
def words(text):
    out = {}
    for w in text.split():
        match (len(w), w[0]):
            case (1, c): out["one"] = c
            case (n, "a" | "b" as c) if n > 2: out[c] = out.get(c, 0) + n
            case (n, _): out[w] = n
    return out
print(words("a bcd abc xyz ab abcd"))
def tree(t):
    match t:
        case (l, op, r):
            a, b = tree(l), tree(r)
            match op:
                case "+": return a + b
                case "*": return a * b
                case _: raise ValueError(op)
        case n: return n
print(tree(((1, "+", 2), "*", (3, "+", (4, "*", 5)))))
def opt(x=None, *args, **kw):
    match args, kw:
        case (), {}: return ("none", x)
        case (a,), {"k": k}: return (a, k)
        case (a, *r), _: return (a, r)
print(opt(), opt(1, 2, k=3), opt(1, 2, 3), opt(1, 4))
def nonlocal_():
    c = 0
    def inc():
        nonlocal c
        c += 1
        return False
    match c:
        case 0 if inc(): return "a"
        case 1: return "wrong"
        case 0: return f"right {c}"
print(nonlocal_())
def t(e):
    try: raise e
    except (KeyError, ValueError) as err:
        match err:
            case KeyError(): return "k"
            case _: return "v"
print(t(KeyError(1)), t(ValueError()))
def lst(xs):
    match xs:
        case []: return 0
        case [x, *rest]: return x + lst(rest)
print(lst([1, 2, 3, 4]), lst((1, 2.5)))
def match(case): return case + 1
print(match(1)); print((match)(2)); match (3)
print([match
  (4)])
_ = 7
match _:
    case 7: print("underscore", _)
match -_:
    case -7: print("neg")
