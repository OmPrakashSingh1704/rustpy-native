class Cell:
    def __init__(self, items): self.items = items
    def __repr__(self): return "(" + " ".join(str(i) for i in self.items) + ")"
def parse(ts):
    t = ts.pop(0)
    if t == "(":
        out = []
        while ts[0] != ")": out.append(parse(ts))
        ts.pop(0)
        return Cell(out)
    return int(t) if t.isdigit() else t
def ev(x):
    if isinstance(x, int): return x
    if isinstance(x, str): raise NameError(x)
    op, *args = x.items
    vals = [ev(a) for a in args]
    if op == "+": return sum(vals)
    r = 1
    for v in vals: r *= v
    return r
e = parse("( + 1 ( * 2 3 ) ( + 4 5 ) )".split())
print(e, ev(e))
