# Deques with items of different types in one program.
from collections import deque
import collections as c


class Queue:
    def __init__(self):
        self.items = deque()

    def reset(self, items):
        self.items = deque(items)


class History(deque):
    def last(self):
        return self[-1]


def make(items):
    return deque(items)


numbers = deque([1, 2])
pairs: deque = deque([(1, "a")])
n, s = pairs.popleft()
print(n + 1, s.upper(), numbers.pop() + 1)
q = Queue()
q.reset("ab")
q.items.append("c")
print(q.items, "".join(q.items))
either = deque([1]) if len(numbers) else deque([2, 3])
either.append(4)
print(either, isinstance(either, deque), isinstance(numbers, (deque, list)), isinstance([1], deque), isinstance(q, c.deque))
print(deque([1, 2]) == deque([1, 2]), deque([1]) == [1], deque([1]) != deque(["a"]), deque("a") == deque(["a"]))
print(make([1]), make("ab"), [x + 1 for x in make([5])])
h = History([1.5])
h.append(2.5)
print(h.last(), len(h), isinstance(h, deque), sum(h))
groups = [deque(), deque()]
groups[0].append("x")
print(groups, type(numbers).__name__, len(groups[1]))
by = {"a": deque([1], maxlen=2)}
by["a"].extend([2, 3])
print(by)
best = None
for d in (deque([1, 2, 3]), deque([4])):
    if best is None or len(d) > len(best):
        best = d
print(best, deque([deque([1]), deque([2])]))
print(deque([1, 2]) + deque([3]), deque(range(3)), deque(x for x in "ab"), deque({"k": 1}), list(enumerate(deque("ab"))))


# The class itself, and operands that do not fit.
d = deque([1])
print(type(d) is deque, type(d) == deque, type(d) != deque)
for attempt in (lambda: d + [2],):
    try:
        print(attempt())
    except TypeError as error:
        print(error)
