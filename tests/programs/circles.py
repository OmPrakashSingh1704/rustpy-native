# circles
class Node:
    def __init__(self, n):
        self.n = n
        self.next = None
        self.kids = []
        self.up = None
        self.table = {}
    def add(self, k):
        k.up = self
        self.kids.append(k)
        self.table[k.n] = k
        return self
total = 0
for i in range(60000):
    a = Node(i)
    b = Node(i + 1)
    a.next = b
    b.next = a
    a.add(b)
    total += a.next.next.n + b.up.n
print(total)
keep = Node(0)
at = keep
for i in range(30000):
    at.next = Node(i)
    at.next.up = at
    at = at.next
n = 0
while at.up is not None:
    at = at.up
    n += 1
print(n, at is keep)
class Button:
    def __init__(self):
        self.count = 0
        self.click = lambda: self.count
        self.other = self.press
    def press(self):
        self.count += 1
        return self.count
for i in range(30000):
    x = Button()
    x.other()
print(x.click(), x.count)
def make():
    def even(n):
        return True if n == 0 else odd(n - 1)
    def odd(n):
        return False if n == 0 else even(n - 1)
    return even
print(sum([1 for i in range(20000) if make()(i % 7)]))
