import csv, random, sys
class Out:
    def __init__(self): self.parts = []
    def write(self, text): self.parts.append(text); return len(text)
o = Out(); w = csv.writer(o)
print(w.writerow(["a", 1, 2.5, None, True, "x,y", 'q"q', "l\nm"])); w.writerows([[1, 2], [3, 4]]); w.writerow((1, "b")); w.writerow([""]); w.writerow([])
print(o.parts)
random.seed(3)
for i in range(200):
    row = ["".join([random.choice("ab,\"' \\\n\r;") for _ in range(random.randrange(5))]) for _ in range(random.randrange(4))]
    mixed = [random.choice([None, 1, 2.5, "a", "", "x,y", True]) for _ in range(random.randrange(4))]
    a, b = [random.random() < 0.5 for _ in range(2)]
    q = random.randrange(6); o = Out()
    w = csv.writer(o, quoting=q, escapechar="\\" if a else None, doublequote=b, lineterminator=random.choice(["\n", ";", "\r\n"]))
    try: w.writerow(row); w.writerow(mixed)
    except csv.Error as e: print(e)
    print(row, mixed, a, b, q, o.parts)
