import copy
class N:
    def __init__(self, v, n): self.v = v; self.n = n
h = None
for i in range(100000): h = N(i, h)
c = copy.deepcopy(h); s = 0
while c is not None: s += c.v; c = c.n
print(s)
for i in range(300):
    a = N(1, None); a.n = a; b = copy.deepcopy(a)
d = {(i, str(i)): [i, [i]] for i in range(50000)}; e = copy.deepcopy(d); print(len(e), e[(7, "7")], e == d)
