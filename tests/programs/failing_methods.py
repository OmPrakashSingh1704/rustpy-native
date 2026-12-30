# Methods that Python calls itself, and that only raise.
class Bad:
    def __eq__(self, other):
        raise ValueError("eq")
    def __lt__(self, other):
        raise ValueError("lt")
    def __hash__(self):
        return 1
    def __str__(self):
        raise ValueError("str")
    def __len__(self):
        raise ValueError("len")

class Unhashable:
    def __hash__(self):
        raise TypeError("no hash")
    def __bool__(self):
        raise ValueError("bool")
    def __repr__(self):
        raise ValueError("repr")

def attempt(action):
    try:
        print(action())
    except (ValueError, TypeError) as e:
        print(type(e).__name__, e)

a, b = Bad(), Bad()
attempt(lambda: len({a, b}))
attempt(lambda: a == b)
attempt(lambda: [a] == [b])
attempt(lambda: a < b)
attempt(lambda: len(sorted([a, b])))
attempt(lambda: str(a))
attempt(lambda: len(a))
u = Unhashable()
attempt(lambda: len({u}))
attempt(lambda: 1 if u else 2)
attempt(lambda: str([u]))
