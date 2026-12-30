# Generators: values are calculated one at a time.
def primes():
    found = []
    n = 2
    while True:
        if all(n % p for p in found):
            found.append(n)
            yield n
        n += 1


def take(count, items):
    for _, item in zip(range(count), items):
        yield item


print(*take(12, primes()))
print(sum(p * p for p in take(100, primes())))
