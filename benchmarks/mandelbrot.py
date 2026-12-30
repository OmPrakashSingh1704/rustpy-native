def mandel(size, limit):
    inside = 0
    for row in range(size):
        for col in range(size):
            cr = col / size * 3.0 - 2.0
            ci = row / size * 2.0 - 1.0
            x = 0.0
            y = 0.0
            n = 0
            while n < limit and x * x + y * y < 4.0:
                t = x * x - y * y + cr
                y = 2.0 * x * y + ci
                x = t
                n += 1
            if n == limit:
                inside += 1
    return inside
print(mandel(300, 200))
