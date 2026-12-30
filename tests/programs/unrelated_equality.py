class N:
    def __init__(self, v): self.v = v
    def __ne__(self, o):
        if isinstance(o, int): return NotImplemented
        if not isinstance(o, N): return NotImplemented
        return self.v != o.v
class R:
    def __init__(self): self.v = 1; self.z = 1
    def __eq__(self, o): return self.v == o.v
print(N(1) != N(2), N(1) != N(1), N(1) != R())
print(N(1) == 3, 3 != N(1), N(1) != N(1), R() != N(1), R() == N(2))
class Z: pass
print(N(1) != Z(), R().v)
