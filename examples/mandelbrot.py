# Complex numbers.
def escapes(c):
    z = 0j
    for step in range(60):
        z = z * z + c
        if abs(z) > 2:
            return step
    return 60


for row in range(21):
    line = ""
    for col in range(64):
        steps = escapes(complex(col / 24 - 2, row / 9 - 1.1))
        line += " .:-=+*#%@"[min(steps // 4, 9)]
    print(line.rstrip())
