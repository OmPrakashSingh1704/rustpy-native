def numbers(n):
    out = []
    x = 12345
    for i in range(n):
        x = (x * 1103515245 + 12345) % 2147483648
        out.append(x)
    return out
xs = numbers(1000000)
xs.sort()
print(xs[0], xs[500000], xs[-1])
