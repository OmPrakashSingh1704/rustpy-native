class N:
    def __init__(self, n): self.n = n
    def __index__(self): return self.n
xs = [10, 20, 30, 40]
print(xs[N(2)], xs[N(1):N(3)], "abc"[N(1)], (1, 2, 3)[N(0)])
print(list(range(N(3))), hex(N(255)), bin(N(5)), oct(N(8)))
xs[N(0)] = 5
del xs[N(1)]
print(xs, int(N(7)), [0] * 2)
class B:
    def __bytes__(self): return b"ab\x00"
print(bytes(B()), bytes(b"x"), len(bytes(B())))
