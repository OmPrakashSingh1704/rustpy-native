def is_prime(n):
    if n < 2:
        return False
    d = 2
    while d * d <= n:
        if n % d == 0:
            return False
        d += 1
    return True

count = 0
for n in range(20000):
    if is_prime(n):
        count += 1
print(count)

def mandelbrot(width, height):
    for row in range(height):
        line = ""
        for col in range(width):
            cr = col / width * 3.0 - 2.0
            ci = row / height * 2.0 - 1.0
            x = 0.0
            y = 0.0
            n = 0
            while n < 50 and x * x + y * y < 4.0:
                t = x * x - y * y + cr
                y = 2.0 * x * y + ci
                x = t
                n += 1
            line += "#" if n == 50 else "."
        print(line)

mandelbrot(60, 20)
