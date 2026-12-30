# objects in motion while circles are searched, errors inside iteration
class N:
    made = 0
    def __init__(self, n, other=None):
        self.n = n
        self.me = self
        self.other = other
        self.peers = [self]
        N.made += 1
    def __hash__(self):
        return self.n % 7
    def __eq__(self, o):
        N(0)
        return self.n == o.n
    def __iter__(self):
        return It(self)
class It:
    def __init__(self, node):
        self.node = node
        self.left = 3
        self.me = self
    def __next__(self):
        if self.left == 0:
            raise StopIteration
        self.left -= 1
        if self.node.n == 13 and self.left == 1:
            raise ValueError("bad " + str(self.node.n))
        return N(self.node.n + self.left, self.node)
total = 0
table = {}
for i in range(3000):
    try:
        for a, (b, c) in zip(N(i % 20), zip(N(i % 5), [N(1), N(2), N(3)])):
            total += a.n + b.n + c.n + a.other.n
            table[a] = [b, c]
    except ValueError as e:
        total += len(str(e))
print(total, len(table), sorted([k.n for k in table]), N.made > 60000)
print(sum([len(v) for v in table.values()]), table[N(3)][0].n)
class E(Exception):
    def __init__(self, msg, who):
        super().__init__(msg)
        self.who = who
        who.err = self
class W:
    def __init__(self):
        self.err = None
for i in range(12000):
    w = W()
    try:
        raise E("e" + str(i), w)
    except E as e:
        k = e.who.err
print(k, k.who.err is k)
def closures():
    fs = []
    for i in range(3):
        def f(d):
            return i + d + (fs[d](0) if d else 0)
        fs.append(f)
    return fs[1](2)
print(sum([closures() for _ in range(8000)]))
