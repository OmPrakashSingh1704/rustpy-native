# Functions as values, closures and decorators.
def cached(function):
    known = {}

    def wrapper(n):
        if n not in known:
            known[n] = function(n)
        return known[n]

    return wrapper


@cached
def ways(steps):
    """In how many ways can one climb the stairs, 1 to 3 steps at a time?"""
    if steps < 0:
        return 0
    if steps == 0:
        return 1
    return ways(steps - 1) + ways(steps - 2) + ways(steps - 3)


print([ways(n) for n in range(10)])
print(ways(60))
table = {"double": lambda x: x * 2, "square": lambda x: x * x}
for name, function in table.items():
    print(name, list(map(function, [1, 2, 3])))
