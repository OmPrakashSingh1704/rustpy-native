# Dicts, sets, text and sorting.
text = """the quick brown fox jumps over the lazy dog
the dog sleeps and the fox runs away"""

counts = {}
for word in text.split():
    counts[word] = counts.get(word, 0) + 1

for word in sorted(counts, key=lambda w: (-counts[w], w))[:5]:
    print(f"{word:<6} {'#' * counts[word]}")

first, second = [set(line.split()) for line in text.splitlines()]
print("in both lines:", ", ".join(sorted(first & second)))
