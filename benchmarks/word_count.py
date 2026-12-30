def run(n):
    text = "the quick brown fox jumps over the lazy dog and runs away from the angry bear"
    counts = {}
    for i in range(n):
        for word in text.split():
            if word in counts:
                counts[word] += 1
            else:
                counts[word] = 1
    return counts
c = run(60000)
print(c["the"], len(c), sorted(c)[0])
