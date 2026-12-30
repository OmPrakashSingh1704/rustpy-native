"""List and dict comprehensions, with their own scopes."""
x = "outer"
print([x * x for x in range(5)], x)
print([a + b for a in [1, 2] for b in [10, 20] if a * b != 20], [x for x in "abc" if x != "b"])
print([[i * j for j in range(3)] for i in range(3)], [y for row in [[1], [2, 3]] for y in row])
print([n for n in range(20) if n % 2 if n % 3], [], [None for i in range(2)])
print({k: len(k) for k in ["a", "bb", "a"]}, {i: str(i) + "!" for i in range(3) if i != 1})
d = {"x": 1, "y": 2}
print([k for k in d], [v * 2 for v in d.values()], [k + str(v) for k, v in d.items()], {v: k for k, v in d.items()})
grid = [[0] * 3 for i in range(2)]
grid[0][1] = 5
print(grid, sum([sum(row) for row in grid]), "".join([str(n) for n in range(5)]))
total = 0

def scoped(items, x):
    global total
    doubled = [x * 2 for x in items]
    total += len(doubled)
    return [x + str(y) for y in [z for z in doubled if z]]

print(scoped([1, 0, 2], "p"), total, scoped([2.5], "q"))

def add(n):
    global total
    total += n
    return total

print([add(i) for i in range(4)], total, [add(1) + v for v in [total, total]])
names = ["n" + str(i) for i in range(3)]
print(names, [n + m for n in names for m in names if n < m], [names for i in range(2)])
rows = [[]  for i in range(2)]
rows[0].append("s" + str(1))
print(rows, [r + ["t"] for r in rows], [len(r) or -1 for r in rows], [i if i else 9 for i in range(3)])
for i in [i for i in range(3) if i]:
    for j in [i * k for k in range(2)]:
        print(i, j, end=";")
print()
if [n for n in names if n == "n2"]:
    print("some")
primes = [p for p in range(2, 50) if not [f for f in range(2, p) if p % f == 0]]
print(primes)
