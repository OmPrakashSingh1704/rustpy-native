# ChainMap of Counters: a missing key counts 0, as in CPython
from collections import ChainMap, Counter

counts = ChainMap(Counter("aab"), Counter("bcc"))
print(counts["a"], counts["c"], counts["z"], len(counts), sorted(counts))
counts["z"] += 2
print(counts["z"], counts.maps, counts.get("q"), "q" in counts)
