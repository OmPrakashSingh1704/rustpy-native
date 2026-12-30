class V:
    def __init__(self, x): self.x = x
    def __eq__(self, o):
        if isinstance(o, V): return self.x == o.x
        return self.x == o
print(V(5) == 5, 5 == V(5), V(5) != 5, V("a") == "a", V(1) == "a", V(1) == None, V(2) == V(2))
def find(): return None if len("a") > 1 else V(3)
print(find() == 3)
xs = [V(5), 5, "a", None]
for a in xs:
    for b in xs:
        print(a == b, a != b, end=" ")
print()
class W: pass
print(W() == 1, W() != "a", [W(), 1][0] == 1, [W(), 1][1] == 1)
