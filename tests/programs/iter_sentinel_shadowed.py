# Only the real StopIteration ends a loop over iter(function, sentinel)
class StopIteration(Exception):
    pass


n = [0]


def f():
    n[0] += 1
    if n[0] == 3:
        raise StopIteration("mine")
    return n[0]


try:
    for v in iter(f, 0):
        print(v)
except Exception as error:
    print("raised", type(error).__name__, error)
n[0] = 0
try:
    print(list(iter(f, 0)))
except Exception as error:
    print("raised", type(error).__name__, error)
