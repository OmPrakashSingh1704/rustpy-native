class Row:
    def __init__(self, items): self.items = list(items)
    def __len__(self): return len(self.items)
    def __getitem__(self, i):
        if isinstance(i, slice):
            return Row(self.items[i])
        return self.items[i]
    def __repr__(self): return f"Row({self.items})"
r = Row([0, 1, 2, 3, 4, 5, 6, 7])
print(r[1], r[-1], r[1:3], r[:], r[::2], r[::-1], r[5:1:-2], r[-3:], r[10:], r[:2][0])
class Show:
    def __getitem__(self, k):
        print(k)
        return k
    def __setitem__(self, k, v):
        print("set", k, v)
    def __delitem__(self, k):
        print("del", k)
s = Show()
s[1]
s[1:2]
x = s[::3]
print(x.start, x.stop, x.step, x == slice(None, None, 3))
s[1:2] = [5]
s[:] = "abc"
del s[2:]
del s[4]
print([1, 2, 3, 4][slice(1, 3)], "hello"[slice(None, None, -1)], (1, 2, 3)[slice(2)])
print(slice(5).indices(3), slice(None, None, -1).indices(4), slice(-2, None).indices(5))
class Matrix:
    def __init__(self, rows): self.rows = rows
    def __getitem__(self, key):
        if isinstance(key, tuple):
            r, c = key
            return self.rows[r][c]
        if isinstance(key, slice):
            start, stop, step = key.indices(len(self.rows))
            return [self.rows[i] for i in range(start, stop, step)]
        return self.rows[key]
m = Matrix([[1, 2], [3, 4], [5, 6]])
print(m[1], m[1, 0], m[1:], m[::-1])
xs = [1, 2, 3]
n = 1
print(xs[n], xs[len(xs) - 1], xs[n:])
