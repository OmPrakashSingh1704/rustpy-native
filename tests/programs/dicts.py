"""Dicts: every operation, order, nesting, inference and ownership."""
ages = {"ann": 31, "bob": 25}
ages["cy"] = 40
ages["ann"] += 1
print(ages, len(ages), ages["bob"], "bob" in ages, "dan" not in ages, ages.get("dan", -1), ages.get("cy", 0))
for name in ages:
    print(name, ages[name], end="; ")
print()
for name, age in ages.items():
    if age < 30:
        continue
    print(name, age, end="; ")
else:
    print("end")
for age in ages.values():
    if age == 25:
        break
print(age, sum(ages.values()), max(ages.values()), sorted(ages), sorted(ages.values()), list(ages.keys()), list(ages))
print(25 in ages.values(), "ann" in ages.keys())
del ages["bob"]
ages["bob"] = 1
print(ages, ages.pop("ann"), ages.pop("zed", 7), ages.pop("cy", 7), ages)
print({}, {1: 2} == {1: 2}, {1: 2} == {1: 3}, {1: 2, 3: 4} == {3: 4, 1: 2}, {1: 2} != {}, not {}, bool({0: 0}))
print({1: 1.5}, {True: "x"}, {2.5: None, -0.0: None}, {"it's": [1, 2]}, {"a": {"b": {"c": 1}}}, str({"k": "v"}) + "!")
print({0.0: "zero"}[-0.0], {"a": 1, "b": 2, "a": 3})

# Types inferred from later use.
counts = {}
for w in "the cat and the dog and the bird".split():
    counts[w] = counts.get(w, 0) + 1
print(counts)
groups = {}
for w in ["apple", "avocado", "banana", "cherry", "blueberry"]:
    groups.setdefault(w[0], []).append(w)
print(groups)
index = {}
for w in ["x", "y", "x"]:
    if w not in index:
        index[w] = []
    index[w].append(len(index))
    index[w] += [0]
print(index)
never = {}
print(never, len(never), never == {})
declared: dict[str, int] = {}

def tally(target, letters):
    for c in letters:
        if c in target:
            target[c] += 1
        else:
            target[c] = 1
    return target

print(tally(declared, "mississippi"), declared)
alias = declared
copy = declared.copy()
alias["z"] = 0
copy.clear()
print(declared, copy, alias == declared)
declared.update({"m": 100, "new": 5})
declared.update(declared)
print(declared)
deep = {"a": {"x": 1}, "b": {}}
deep["b"]["y"] = 2
deep["a"]["x"] *= 10
print(deep, deep["b"], [deep], {1: [{2: "t"}]})

# Many keys: growth, removal, reuse and order.
big = {}
for i in range(5000):
    big[i * 7919 % 10007] = i
for i in range(0, 5000, 3):
    del big[i * 7919 % 10007]
for i in range(100):
    big[-i] = i
check = 0
for k, v in big.items():
    check = (check * 31 + k * 7 + v) % 1000003
print(len(big), check, big[7919], big.get(0, -5), 15838 % 10007 in big)
queue = {i: str(i) for i in range(5)}
while queue:
    first = list(queue)[0]
    print(queue.pop(first), end=" ")
    if first == 2:
        queue[100] = "extra" + str(first)
print(queue)

# Strings owned by dicts.
names = {"k" + str(i): "v" + str(i) for i in range(4)}
kept = names["k1"]
names["k1"] = "changed" + str(1)
names["k2"] += "!"
key = "k" + str(3)
names[key] = names[key] + names[key]
print(names, kept, names.pop("k" + str(0)), names)
print(names.get("nope", "default" + str(1)), names.setdefault("k1", "unused" + str(1)), names.setdefault("k9", "used" + str(2)), names)
table = {"p": 1}

def replace_table():
    global table
    table = {"q": 5}
    return 10

table["p"] += replace_table()
print(table)

def shrink(d, k):
    d.pop(k)
    return 0

pair = {"a": "one" + str(1), "b": "two" + str(2)}
print(pair["a"], shrink(pair, "a"), pair)
for t, us in {"t" + str(1): ["u" + str(2)]}.items():
    us.append(t)
    print(t, us)

def find(d, wanted):
    for k, v in d.items():
        if v == wanted:
            return k
    return "none"

print(find(pair, "two2"), find(pair, "x"), find({"n": 1, "m": 2}, 2))
memo = {}

def fib(n):
    if n < 2:
        return n
    if n in memo:
        return memo[n]
    memo[n] = fib(n - 1) + fib(n - 2)
    return memo[n]

print(fib(80), len(memo))
