import csv
class Out:
    def __init__(self): self.parts = []
    def write(self, text): self.parts.append(text); return len(text)
for row in csv.DictReader(["name,age\n", "Ann,3\n", "\n", "Bob,4\n"]): print(row, row["name"])
r = csv.DictReader(["1,2"], fieldnames=["x", "y"]); print(r.fieldnames, list(r), r.line_num)
for row in csv.DictReader(["a,b,c", "1,2"], restval="-"): print(row)
o = Out(); w = csv.DictWriter(o, fieldnames=["a", "b"]); w.writeheader(); w.writerow({"a": 1, "b": "x"}); w.writerow({"b": "y"}); w.writerows([{"a": 2, "b": "z"}]); print(o.parts)
try: w.writerow({"c": 1})
except ValueError as e: print(e)
import os, tempfile
name = os.path.join(tempfile.mkdtemp(), "numbers.csv")
with open(name, "w", newline="") as f:
    w = csv.writer(f); w.writerow(["n", "sq"]); w.writerows([[i, i * i] for i in range(5)])
with open(name, newline="") as f: print(sum([int(row["sq"]) for row in csv.DictReader(f)]))
with open(name, newline="") as f:
    rows = csv.reader(f); header = next(rows); print(header, [row for row in rows])

os.remove(name)
os.rmdir(os.path.dirname(name))
