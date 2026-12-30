args = (1, 9, 3)
window = range(*args)
found = []
found += window
found += range(*[2])
print(window, found, 4 in window, len(range(*args)), list(range(*args[:2])))
for bounds in [[3], [1, 4], [5, 0, -2]]:
    r = range(*bounds)
    print(r, list(r), [i for i in range(*bounds)], sum(range(*bounds)))
for bad in [[], [1, 2, 0], [1, 2, 3, 4]]:
    try: print(range(*bad))
    except (TypeError, ValueError) as e: print(type(e).__name__, e)
x = [9]
x += range(2)
x.extend(range(3, 5))
x[1:2] = range(7, 9)
print(x, range(3) == range(0, 3))
