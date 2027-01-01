import csv, base64, hashlib
from pathlib import Path
def run(cmd):
    match cmd.split():
        case ["add", *nums]:
            import operator
            from functools import reduce
            return str(reduce(operator.add, [int(n) for n in nums]))
        case ["hash", text]:
            def h(t): return hashlib.md5(t.encode()).hexdigest()
            return h(text)
        case ["b64", text]: return base64.b64encode(text.encode()).decode()
        case ["path", p]: return Path(p).suffix
        case []: return "empty"
        case [other, *_]: return f"unknown {other}"
for c in ["add 1 2 3", "hash abc", "b64 hi", "path a/b.txt", "", "zzz 1"]: print(run(c))
for row in csv.reader(["a,1", "b,2"]):
    match row:
        case ["a", n]: print("A", n)
        case [name, n]: print(name, n)
