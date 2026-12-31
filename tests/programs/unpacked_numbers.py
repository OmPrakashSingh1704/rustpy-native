# pow(*values) and divmod(*values) of tuples act as the builtins themselves
class Number:
    def __init__(self, n):
        self.n = n

    def __pow__(self, other):
        return f"pow {self.n} {other}"

    def __divmod__(self, other):
        return (self.n // other, self.n % other)


def made():
    print("made once")
    return (7, 3)


triple = (2, 10, 1000)
mixed = (2.5, 2)

print(pow(*triple), pow(*mixed), pow(*(10, 3), 7))
print(divmod(*made()), pow(*made()), divmod(*(7.5, 2)), divmod(*(-7, 2)))
print(pow(*(Number(3), 2)), divmod(*(Number(9), 4)))
big = (3, 100)
print(pow(*big), divmod(*(10 ** 30, 7)))
one = (1,)
four = (1, 2, 3, 4)
try:
    print(pow(*one))
except TypeError as error:
    print("TypeError", error)
try:
    print(pow(*four))
except TypeError as error:
    print("TypeError", error)
try:
    print(divmod(*(1, 0)))
except ZeroDivisionError as error:
    print("ZeroDivisionError", error)
