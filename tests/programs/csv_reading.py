import csv, random
for row in csv.reader(["a,b,c\n", '1,"x, y",3\n', '"he said ""hi""",,\n', "\n", 'multi,"line\n', 'two",z']): print(row)
for row in csv.reader(["a;b", "c;d"], delimiter=";"): print(row)
r = csv.reader(["a b", "c"], delimiter=" "); print(next(r), r.line_num, list(r), r.line_num)
random.seed(1)
for i in range(200):
    lines = ["".join([random.choice("ab,,\"\"' \\") for _ in range(random.randrange(9))]) + random.choice(["\n", "\r\n", "", "\n"]) for _ in range(random.randrange(1, 4))]
    a, b, c, d = [random.random() < 0.5 for _ in range(4)]
    esc = "\\" if a else None
    try: print(lines, a, b, c, d, list(csv.reader(lines, escapechar=esc, doublequote=b, skipinitialspace=c, strict=d)))
    except csv.Error as e: print(lines, "Error", e)
    print(list(csv.reader(lines, quoting=csv.QUOTE_NONE, escapechar=esc)))
