# Updates of variables that hold several types.
rows = [{1: 1}, {2: 2}]
rows[0].update(rows[1])
rows[0] |= rows[1]
print(rows)
rows = [[1], [2]]
rows[0].extend(rows[1])
rows[0] += rows[1]
print(rows)
rows = [{1}, {2}]
rows[0].update(rows[1])
rows[0] |= rows[1]
print(rows, rows[0] | rows[1], rows[0] - rows[1])
rows = ["a", "b"]
rows[0] += rows[1]
print(rows, rows[0].replace(rows[1], rows[0]))
rows = [(1, 2), (3,)]
print(rows[0] + rows[1])
vals = [{1: 2}, [3], "x", 4, None, {5}]
for a in vals:
    for b in vals:
        for op in range(4):
            try:
                if op == 0 and isinstance(a, dict): a.update(b) if not isinstance(b, str) else None
                elif op == 1 and isinstance(a, list): a.extend(b)
                elif op == 2 and isinstance(a, set): a.update(b)
                elif op == 3: print(a + b, end=" ")
            except (TypeError, ValueError) as e: print(type(e).__name__, end=" ")
print(vals[:-1], len(vals[-1]))
