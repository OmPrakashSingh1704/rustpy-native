def f(a): return a ** 99
print(f(98), f(1), f(-1), f(0), f(True), f(2.0))
x = 3
y = x ** 100
print(y, y % 7)
for b in [2, 3, 7, 10, 98, 4294967296, 2 ** 63, 2 ** 64, 10 ** 25]:
    p = b ** 99
    q = b ** 150
    print(p, q // p, q % (p - 1), q % 1000000007, len(str(q)))
    for m in [3, 4294967295, 4294967297, 10 ** 18, 10 ** 19, 2 ** 63, 2 ** 64 - 1]:
        print(p // m % 1000003, -p % m, end=" ")
    print()
print(10 ** 200 - 1, len(str(3 ** 9000)))
