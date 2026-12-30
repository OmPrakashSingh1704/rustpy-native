import json
import os

path = "json_files_test.json"
data = {"é": ["😀", 1, 2.5, None, {"a": []}]}
with open(path, "w", encoding="utf-8") as file:
    json.dump(data, file, indent=2, ensure_ascii=False)
with open(path, encoding="utf-8") as file:
    print(len(file.read()))
with open(path, encoding="utf-8") as file:
    loaded = json.load(file)
print(loaded == data, loaded["é"][1:])
with open(path, "rb") as file:
    print(json.load(file) == data)

with open(path, "w") as file:
    for i in range(3):
        json.dump({"id": i, "square": i * i}, file, separators=(",", ":"))
        file.write("\n")
with open(path) as file:
    rows = [json.loads(line) for line in file]
print(rows, sum(row["square"] for row in rows))
with open(path) as file:
    try:
        json.load(file)
    except json.JSONDecodeError as error:
        print(error)
os.remove(path)
