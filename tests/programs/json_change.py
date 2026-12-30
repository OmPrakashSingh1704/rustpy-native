import json

data = json.loads('{"name": "Ann", "n": 3, "tags": ["a", "b"], "in": {"x": [1, [2]]}}')
data["new"] = 5
data["n"] += 1
data["name"] = None
data["tags"].append("c")
data["tags"][0] = {"k": 1}
data["in"]["x"][1][0] += 5
data["in"]["y"] = {"q": [None]}
data["in"]["y"]["q"].append(1.5)
data.setdefault("s", []).append(1)
data.setdefault("s", []).append(2)
print(data, data.pop("n"), data.pop("n", None), data["tags"].pop())
del data["new"]
data.update({"u": 1})
data.update(json.loads('{"u": 2, "v": [3]}'))
print(data, json.dumps(data))

# A list is the same object in both places.
numbers = [1, 2]
same = numbers
data = json.loads("{}")
data["numbers"] = numbers
same.append(3)
data["numbers"].append(4)
print(data, numbers, sum(same))


class Box:
    def __init__(self):
        self.items = [1]

    def add(self, item: int):
        self.items.append(item)


def extended(items):
    data["items"] = items
    items.append(9)
    return items


box = Box()
data["box"] = box.items
box.add(2)
words = "a b".split()
print(extended(words), data)
words.append("c")
config = {"host": "x", "port": 80}
config.update(data)
print(config)

# With keys that come from the data
data = json.loads('{"b": 1, "a": 2, "k": [5, "a"]}')
keys = data["k"]
print(data[keys[1]], data.get(keys[1]), keys[1] in data, data.pop(keys[1]))
try:
    print(data[keys[0]])
except (KeyError, TypeError):
    print("no such key")
for key in data:
    data[key] = [data[key], key]
swapped = {}
for key, value in data.items():
    swapped[value[1]] = value[0]
swapped[7] = 1
print(data, swapped)

# Something that contains itself
data["k"][0] = data["k"]
data["self"] = data
print(data)
try:
    json.dumps(data)
except ValueError as error:
    print(error)
del data["self"]
data["k"][0] = None
