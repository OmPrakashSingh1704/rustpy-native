import sys


class Parts:
    def __init__(self): self.parts = []
    def write(self, text): self.parts.append(text)


p = Parts()
row, pair = [1, 2, 3], (4, "x")
print(*row, file=p)
print("a", *row, *pair, sep="-", end=".", file=p)
print(*[], file=p)
print(*pair, file=p, flush=False)
print(*(i * i for i in row), sep=", ", file=p)
print(p.parts)
print(*row, file=sys.stdout)
print("b", *row, sep="", file=sys.stdout, flush=True)
print(*pair, *row, flush=True)
print(*row, file=None)
def show(*args): print(*args, sep="|", file=p)
show(1, "two", 3.5)
show()
print(p.parts[-7:])
