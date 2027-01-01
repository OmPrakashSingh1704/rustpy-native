import bisect as bisect
a = [1, 3, 3, 5]
print(bisect.bisect(a, 3), bisect.bisect_left(a, 3), bisect.bisect_right(a, 9), bisect.bisect_left(a, 3, 2), bisect.bisect_left(a, 3, 0, 1))
bisect.insort(a, 4); bisect.insort_left(a, 0); print(a)
w = ["a", "ccc"]
bisect.insort(w, "bb", key=len); print(w, bisect.bisect_left(w, 2, key=len))
print(bisect.bisect([1.5, 2.5], 2))
try: bisect.bisect_left(a, 1, -1)
except ValueError as e: print(e)
