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

# Different methods are used for different sizes.
total = 0
for size in [1, 2, 11, 12, 13, 31, 32, 33, 39, 40, 41, 63, 64, 65, 79, 80, 81, 109, 110, 111, 160, 230]:
    for low in [0, 1, 2 ** 40 + 12345, 2 ** 62]:
        n = 1
        for i in range(size - 1):
            n = n * 2 ** 64 + (2 ** 64 - 1 if i % 3 else low)
        m = n + 1
        square = n * n
        if square != m * n - n or square // n != n or n ** 2 != square or n ** 3 != square * n:
            print("wrong", size, low)
        most = 2 ** 64 ** 1 * n - 1
        total = (total * 31 + square + most * most + most * n) % (10 ** 50 + 9)
print(total)

# Long numbers are split at powers of ten to print them.
total = 0
power = 1
for length in range(1, 4200):
    power = power * 10
    if length % 97 < 2 or length % 152 < 2:
        for n in [power - 1, power, power + 1, power // 7, power * 2 // 3]:
            text = str(n)
            value = 0
            for i in range(0, len(text), 15):
                part = text[i:i + 15]
                value = value * 10 ** len(part) + int(part)
            if value != n:
                print("wrong", length)
            total = (total * 31 + len(text) + int(text[-12:])) % 1000000007
print(total)
