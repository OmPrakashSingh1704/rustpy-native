def run(n):
    counts = {}
    x = 1
    for i in range(n):
        x = (x * 1103515245 + 12345) % 2147483648
        k = x % 5000
        counts[k] = counts.get(k, 0) + 1
    best = 0
    for k, v in counts.items():
        if v > best:
            best = v
    return best
print(run(2000000))
