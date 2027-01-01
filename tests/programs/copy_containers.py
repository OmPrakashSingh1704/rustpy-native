import copy
a = [[1, 2], [3]]
b = copy.copy(a); c = copy.deepcopy(a)
a[0].append(9); a.append([7])
print(a, b, c, b[0] is a[0], c[0] is a[0])
s = [1]; p = [s, s]; q = copy.deepcopy(p); q[0].append(2); print(q, p, q[0] is q[1])
d = {"a": [1], "b": [2]}; e = copy.copy(d); f = copy.deepcopy(d); d["a"].append(5); del d["b"]; print(d, e, f)
f["c"] = [3]; f.pop("a"); print(f, "b" in f, "a" in f)
t = (1, "x"); print(copy.deepcopy(t), copy.copy(t))
u = ([1], 2); v = copy.deepcopy(u); u[0].append(3); print(u, v)
print(copy.copy(5), copy.deepcopy("x"), copy.deepcopy(2.5), copy.deepcopy(None), copy.deepcopy(2**80), copy.deepcopy(1j), copy.deepcopy(b"a"), copy.deepcopy(True))
st = {1, 2, 3}; w = copy.copy(st); z = copy.deepcopy(st); st.add(4); w.discard(1); z.add(9); print(sorted(st), sorted(w), sorted(z))
fs = frozenset([(1, 2), (3, 4)]); g = copy.deepcopy(fs); print(g == fs, (1, 2) in g)
m = [1, "a", None, [2, "b"], {"k": (1, [2])}, 3.5]; n = copy.deepcopy(m); print(n, n == m)
