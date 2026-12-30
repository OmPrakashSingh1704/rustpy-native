for i in range(3):
    print(i, end=" ")
print()
for i in range(10, 0, -3):
    print(i, end=" ")
print()
for i in range(5, 5):
    print("never")
else:
    print("empty loop else")
step = 2
for i in range(1, 8, step):
    if i == 5:
        print("found")
        break
else:
    print("not printed")
print("last", i)

n = 0
while True:
    n += 1
    if n % 2 == 0:
        continue
    if n > 7:
        break
    print(n, end=",")
print()
while n > 0:
    n -= 4
else:
    print("while else", n)

for i in range(3):
    i = i * 10
    print(i)
for i in range(3):
    for j in range(3):
        if j == i:
            continue
        if j == 2:
            break
        print(i, j)
for i in range(9223372036854775805, 9223372036854775807):
    print(i)
for i in range(-9223372036854775807, 9223372036854775807, 9223372036854775807):
    print(i)

x = 15
if x < 10:
    print("small")
elif x < 20:
    print("medium")
else:
    print("large")
if x: print("one line"); print("two statements")
