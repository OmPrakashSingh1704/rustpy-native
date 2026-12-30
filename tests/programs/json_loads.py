import json

source = """
{"name": "Ann", "tags": ["a", "b"], "n": 3, "f": 1.5, "ok": true, "no": null,
 "in": {"x": [1, [2]]}, "ps": [{"id": 2, "p": 1.5}, {"id": 1, "p": 2}]}
"""
data = json.loads(source)
print(data)
print(data["name"], data["tags"][1], data["n"] + 1, data["in"]["x"][1][0], data["no"] is None, data["ok"] is True)
print(data["n"] * 2, data["f"] / 2, data["n"] - 1.5, -data["n"], data["n"] ** 2, data["name"] + "!", data["name"] * 2)
print(f"{data['name']:>5}|{data['f']:.2f}|{data['n']:03d}")
print(len(data), len(data["tags"]), "name" in data, "x" in data, "a" in data["tags"], 3 in data["tags"], "nn" in data["name"])
print(data.get("name"), data.get("zz"), data.get("zz", 5), data.get("n", 0) + 1, data.get("tags", []))
print(data == json.loads(json.dumps(data)), data["tags"] == ["a", "b"], data["in"] == {"x": [1, [2]]}, data["n"] == 3)

for key, value in data.items():
    print(key, type(value).__name__, isinstance(value, (int, float)), value)
print(sum(p["p"] for p in data["ps"]), max(p["id"] for p in data["ps"]), [p["id"] for p in data["ps"] if p["p"] > 1.6])
print(sorted(data["ps"], key=lambda p: p["id"]), sorted(data["tags"], reverse=True), ",".join(data["tags"]))
print({p["id"]: p["p"] for p in data["ps"]}, sorted(data), max(data, key=lambda k: len(k)))
first, second = data["tags"]
print(first, second, [*data["tags"], 5], {**data["in"], "z": 1}, {"z": 1} | data["in"], dict(data["in"]))


# Functions for any value
def count(value):
    if isinstance(value, dict):
        return sum(count(item) for item in value.values())
    if isinstance(value, list):
        return sum(count(item) for item in value)
    return 1


def upper(value):
    if isinstance(value, dict):
        return {key.upper(): upper(item) for key, item in value.items()}
    if isinstance(value, list):
        return [upper(item) for item in value]
    if isinstance(value, str):
        return value.upper()
    return value


print(count(data), upper(data))


class User:
    def __init__(self, name: str, n: int):
        self.name = name
        self.n = n

    @classmethod
    def load(cls, value):
        return cls(value["name"], value["n"])


user = User.load(data)
print(user.name.lower(), user.n + 1)

# Texts and numbers
print(json.loads('"\\u00e9\\n\\ud83d\\ude00 \\/ \\"\\\\ \\b\\f"') == "é\n😀 / \"\\ \b\f", json.loads('{"\\u0061": 1, "a": 2}'))
print(json.loads("[0, -0, -0.0, 1.0, 1e3, 1E-2, 0.1, 1e400, -1e400, 5e-324, 1e16, NaN, Infinity, -Infinity]"))
big = json.loads("[9223372036854775807, 9223372036854775808, -12345678901234567890123]")
print(big, big[0] + 1, big[1] - 1, -big[2])
print(json.loads(b"[1, \"\xc3\xa9\"]"), json.loads(b"\xef\xbb\xbf5"), json.loads(" \t\r\n5 "))
key = json.loads('"b"')
print(json.loads('{"a": 1, "b": 2}')[key], {"b": 3}[key])


# Wrong uses
def fails(run):
    try:
        run()
    except (TypeError, KeyError, IndexError, AttributeError) as error:
        print(type(error).__name__, error)


fails(lambda: data["zz"])
fails(lambda: data["n"]["a"])
fails(lambda: data["tags"]["a"])
fails(lambda: data["no"]["a"])
fails(lambda: data["tags"][9])
fails(lambda: data["name"] + 1)
fails(lambda: data["name"] < 1)
fails(lambda: len(data["n"]))
fails(lambda: data["n"].upper())
fails(lambda: "-".join(json.loads('["a", 1]')))
fails(lambda: hash(data["in"]))
fails(lambda: print({data["tags"]: 1}))
fails(lambda: print(data["tags"] in {"a": 1}))
fails(lambda: sorted(json.loads('[1, "a"]')))
fails(lambda: {}.update(data["n"]))
fails(lambda: sum(json.loads('[1, "a"]')))
