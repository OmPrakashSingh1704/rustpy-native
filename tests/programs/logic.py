def show(x):
    print("show", x)
    return x

print(1 < 2 < 3, 1 < 3 < 2, 3 > 2 > 1 > 0, 1 == 1 != 2)
print(show(1) < show(5) < show(3) < show(9))
print(0 or 5, 3 or 5, 0 and 5, 3 and 5, "" or "default", 0.0 or 2.5)
print(show(0) and show(1), show(2) or show(3))
print(not 0, not 1, not "", not "a", not 0.0, not None, not not 5)
print(1 if 2 > 1 else 0, "a" if "" else "b")
print(1 == 1.0, 1 < 1.5, 2.5 > 2, 1.5 <= 1, True == 1, True < 2, False == 0.0)
print(9007199254740993 == 9007199254740992.0, 9007199254740993 > 9007199254740992.0)
print(9223372036854775807 < 9223372036854775808.0, 9223372036854775807 == 9223372036854775808.0)
nan = 1e308 * 10 - 1e308 * 10
print(nan == nan, nan != nan, nan < 1, 1 < nan, 1 != nan, 1 == nan, nan >= nan)
if nan:
    print("nan is true")
if 0 or "x" and 1.5:
    print("mixed condition")
print(bool(0), bool("a"), bool(0.0), bool(None), bool(3))
print("a" < "b", "abc" < "abd", "a" == "a", "a" != "a", "Z" < "a", "é" > "z", "ab" > "a")
