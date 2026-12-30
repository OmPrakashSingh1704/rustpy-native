s = "tab\there \"quoted\" \x41\u00e9 \101 \d"
print(s)
print('single' "joined", r"raw\n", """triple
line""")
print(len("héllo"), len(""), "ab" * 3, 2 * "xy", "z" * 0, "z" * -1, "=" * 10)
line = ""
for i in range(5):
    line = line + str(i) + ","
print(line)
print(str(1.0) + str(True) + str(None) + str("s") + str(-5))
print(1, 2, 3, sep="-", end="!\n")
print("a", "b", sep="")
print(None)
print((1 +
       2),  # comment inside brackets
      3)
long = 1 + \
    2
print(long)
