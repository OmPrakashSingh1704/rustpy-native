from typing import Union, Optional
xs: list[int | str] = []
def add(to, v):
    to.append(v)
add(xs, 1); add(xs, "b")
print(xs)
d: dict[str, Union[int, str, None]] = {}
def put(d, k, v): d[k] = v
put(d, "a", 1); put(d, "b", "two"); put(d, "c", None)
print(d)
def f(x: int | str) -> int | str:
    return x
print(f(1), f("a"))
e: list[Optional[Union[int, float]]] = []
print(e)
class A:
    v: int | str = 0
a = A(); a.v = "x"; print(a.v)
b = A(); print(b.v, A.v)
class Stack:
    def __init__(self):
        self.items = []
    def push(self, x):
        self.items.append(x)
        return self
    def pop(self):
        return self.items.pop() if self.items else None
s = Stack().push(1).push("two").push([3])
print(s.pop(), s.pop(), s.pop(), s.pop())
import sys
class Ex(Exception):
    def __init__(self, code):
        super().__init__(code)
        self.code = code
for c in [1, "bad", None]:
    try:
        raise Ex(c)
    except Ex as e:
        print(e.code, e)
class V:
    def __init__(self, x): self.x = x
    def __add__(self, o):
        if isinstance(o, V): return V(self.x + o.x)
        return V(self.x + o)
    def __radd__(self, o): return V(o + self.x)
    def __eq__(self, o): return isinstance(o, V) and o.x == self.x
    def __repr__(self): return f"V({self.x!r})"
print(V(1) + 2, V(1) + V(2.5), 3 + V(4), V("a") + "b")
items = [V(1), 5, V(2)]
t = V(0)
for i in items: t = t + i
print(t, items, V(1) in items, 5 in items, V(5) == 5, items == [V(1), 5, V(2)])
def walk(tree):
    if tree is None: return 0
    left, value, right = tree
    return walk(left) + value + walk(right)
print(walk(((None, 1, None), 2, (None, 3, None))))
expr = ("+", 1, ("*", 2, 3.5))
def ev(e):
    if isinstance(e, tuple):
        op, a, b = e
        return ev(a) + ev(b) if op == "+" else ev(a) * ev(b)
    return e
print(ev(expr))
expr = ["+", 1, ["*", 2, ["+", 3.5, 1]]]
def ev2(e):
    if isinstance(e, list):
        op, a, b = e
        x, y = ev2(a), ev2(b)
        return x + y if op == "+" else x * y
    return e
print(ev2(expr))
def tokens(s):
    out = []
    n = ""
    for c in s + " ":
        if c.isdigit(): n += c
        else:
            if n: out.append(int(n)); n = ""
            if c != " ": out.append(c)
    return out
def rpn(text):
    st, ops = [], {"+": lambda a, b: a + b, "*": lambda a, b: a * b, "-": lambda a, b: a - b}
    for t in tokens(text):
        if t in ops:
            b = st.pop(); a = st.pop()
            st.append(ops[t](a, b))
        else: st.append(t)
    return st[0]
print(tokens("12 3+4*"), rpn("12 3+4*"))
