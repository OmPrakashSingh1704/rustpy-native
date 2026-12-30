# Methods of sets with any number of arguments.

s = {1, 2}
s.update([3], (4, 5), {6})
print(s, s.union([7], {8}), s.intersection([1, 2, 3], {1, 3}), s.difference([1], [2]))
s.intersection_update([1, 2, 3], {1, 3})
s.difference_update([1], [9])
print(s)
s.update()
print(s)

s = {1, 2}
s.update(range(5), {7: 1}, (x * 2 for x in range(3)), map(int, ["11"]))
print(s, s.isdisjoint(range(20, 30)), s.issuperset(range(3)), s.issubset(enumerate([1])))

s = set()
s.update([1], (2, 3), {4}, range(5, 7))
print(s)
s.update(s, [8])
print(s)
s.difference_update(s)
print(s)
def give(x):
    print("give", x)
    return [x]
t = {1, 2, 3}
t.update(give(5), give(6))
t.intersection_update(give(5), t)
print(t, t.update(), t)
class C:
    def __init__(self): self.s = {1}
c = C()
c.s.update([2], [3])
c.s.difference_update([1], [2])
print(c.s, {1}.issubset({1, 2}))
w = set()
w.update("ab", "bc")
print(sorted(w))
print({1, 2, 3}.intersection(), {1, 2}.difference(), {1}.union({"a"}, [2.5]) == {1, "a", 2.5})
