"""Lists: every operation, aliasing, nesting, inference and ownership."""
xs = [3, 1, 2]
print(xs, len(xs), xs[0], xs[-1], xs[1:], xs[:-1], xs[5:], xs[2:1], xs[:], xs[-100:100])
xs[0] = 10
xs[-1] += 5
xs.append(4)
ys = xs
ys.append(99)
print(xs, ys, xs == ys, xs != [1], xs == [])
xs = xs + [1]
print(xs, ys, xs[:2] * 2, 2 * [0], [1] * 0, [True] * 2)
ys += [7, 8]
zs = ys
zs += zs
print(ys, zs.pop(), zs.pop(0), zs.pop(-2), zs)
print(3 in xs, 1 in xs, 1 not in xs, "b" in ["a", "b"], 1.5 in [1.5], "ell" in "hello", "x" not in "hello")
print([1.5, 2.0, 1e20], [True, False], ["it's", 'say "hi"', "both ' \"", "a\n\\\té\x01"], [None, None], [], [[]])
print(str([1, 2]) + "!", bool([]), bool([0]), not [], [1] or [2], [] or [2], [1] and [2])
if xs:
    print("not empty")

# Item types inferred from later use, through aliases, calls and nesting.
empty = []
alias = empty
alias.append("text")
print(empty, alias)
never = []
print(never, len(never), never == never)
declared: list[int] = []

def fill(target, n):
    for i in range(n):
        target.append(i * i)

fill(declared, 6)
print(declared)
grid = []
for r in range(3):
    row = []
    for c in range(4):
        row.append(r * c)
    grid.append(row)
grid[1][2] = -1
grid[2][-1] *= 10
grid[0] += [5, 6]
print(grid, grid[1][2], len(grid[0]))
nested = [[]]
nested[0].append(1.5)
print(nested)
shared = [[0] * 2] * 2
shared[0][1] = 9
print(shared)

def countdown(n):
    if n == 0:
        return []
    rest = countdown(n - 1)
    rest.append(n)
    return rest

def quicksort(items):
    if len(items) <= 1:
        return items
    pivot = items[0]
    less = []
    more = []
    for x in items[1:]:
        if x < pivot:
            less.append(x)
        else:
            more.append(x)
    return quicksort(less) + [pivot] + quicksort(more)

print(countdown(5), quicksort([3, 6, 1, 8, 2, 9, 2]), quicksort(["pear", "apple", "fig"]), quicksort([2.5, -1.0]))

# Loops: live length, break, else and return while iterating.
grow = [1]
for x in grow:
    if x < 6:
        grow.append(x + 1)
print(grow, x)
for word in ["a", "b", "c"]:
    if word == "b":
        continue
    print(word, end=" ")
else:
    print("done")

def find(rows, wanted):
    for row in rows:
        for item in row:
            if item == wanted:
                return "found " + item
    return "nothing"

print(find([["a"], ["b", "c"]], "b"), find([["a"]], "z"))
for s in ["x", "y"] + ["z"]:
    s += "!"
    if s == "y!":
        break
print(s)

# Strings in lists, and calls that change a list while it is being used.
names = ["ann" + str(1), "bob"]
names[0] += "?"
first = names[0]
names[0] = "gone"
names[1] = names[1] + names[0]
print(first, names)
total = [1, 2, 3]

def replace_total():
    global total
    total = [100, 200]
    return 1

def shrink(items):
    items.pop()
    return 0

print(total[replace_total()], total)
words = ["one" + str(1), "two" + str(2)]
print(words[1], shrink(words), words)
print(words[0] == words.pop(), words)
box = [["deep" + str(0)]]
print(box[0], box.pop(), box)
last = [["p" + str(1)], ["q" + str(2)]].pop()
print(last, [["p"], ["q" + str(3)]][1][0])
[1, 2, 3]
["dropped" + str(1)].append("too")
for word in []:
    print("never")
print(word)

# `+=` assigns the original list back, even if the right side replaced it.
kept = ["old" + str(1)]
rows = [["row" + str(1)]]

def replace_both():
    global kept
    kept = ["new" + str(2)]
    rows[0] = ["other"]
    return ["more"]

before = kept
kept += replace_both()
print(kept, before, rows)
inner = rows[0]
rows[0] += replace_both()
print(kept, rows, inner)
