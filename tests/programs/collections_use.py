# Typical programs that use collections and itertools.
from collections import defaultdict, Counter, deque
import collections
from itertools import groupby, chain, islice
def topo(edges):
    graph = defaultdict(list); indeg = defaultdict(int); nodes = set()
    for a, b in edges:
        graph[a].append(b); indeg[b] += 1; nodes.add(a); nodes.add(b)
    queue = deque(sorted(n for n in nodes if indeg[n] == 0)); order = []
    while queue:
        n = queue.popleft(); order.append(n)
        for m in graph[n]:
            indeg[m] -= 1
            if indeg[m] == 0: queue.append(m)
    return order
print(topo([(1, 2), (1, 3), (2, 4), (3, 4)]), topo([("a", "b"), ("b", "c")]))
def anagrams(words):
    groups = collections.defaultdict(list)
    for w in words: groups["".join(sorted(w))].append(w)
    return [g for g in groups.values() if len(g) > 1]
print(anagrams(["tea", "eat", "tan", "nat", "bat"]))
def window(xs, n):
    it = iter(xs); w = deque(islice(it, n), maxlen=n); out = [list(w)]
    for x in it: w.append(x); out.append(list(w))
    return out
print(window([0, 1, 2, 3, 4], 3), window("abcd", 2))
class Graph:
    def __init__(self): self.adj = defaultdict(set)
    def add(self, a, b): self.adj[a].add(b); self.adj[b].add(a)
    def bfs(self, s):
        dist = {s: 0}; q = deque([(s, 0)])
        while q:
            node, d = q.popleft()
            for m in sorted(self.adj[node]):
                if m not in dist: dist[m] = d + 1; q.append((m, d + 1))
        return dist
g = Graph(); g.add("x", "y"); g.add("y", "z"); print(g.bfs("x"))
text = "to be or not to be that is the question"
c = Counter(text.split()); print(c.most_common(2), Counter(c.values()))
by_len = defaultdict(Counter)
for w in text.split(): by_len[len(w)][w[0]] += 1
print({k: dict(v) for k, v in sorted(by_len.items())})
memo = defaultdict(dict); memo["a"][1] = 2; memo["b"][3] = 4; print(memo["a"], memo)
grid = defaultdict(lambda: "."); grid[(0, 1)] = "#"; grid[1, 1] = "@"
print("".join(grid[(i, 1)] for i in range(3)), len(grid))
def same(a, b): return Counter(a) == Counter(b)
print(same("abc", "cab"), same([1, 2], [2, 2]))
total = Counter()
for w in ["ab", "bc"]: total += Counter(w)
print(total, sorted(total.items(), key=lambda p: (-p[1], p[0])))
stats = defaultdict(lambda: [0, 0.0]); stats["a"][0] += 1; stats["a"][1] += 2.5; print(stats["a"])
for name, count in Counter("aab").items(): print(name, count)
print(list(chain.from_iterable(memo.values())), [k for k, _ in groupby(sorted(c.elements()))][:3])
tree = lambda: defaultdict(int)
t = tree(); t["q"] += 1; print(t["q"], len(c - Counter(["to"])), c & Counter({"to": 1, "be": 5}))
try:
    for k in c: c["new" + k] = 1
except RuntimeError as e: print(e)
