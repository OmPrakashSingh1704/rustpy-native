print((5).as_integer_ratio(), True.as_integer_ratio(), (2**70).as_integer_ratio(), (-3).as_integer_ratio()[0])
for x in [1, 0.5]:
  print(x.as_integer_ratio())
import random
for x in [0.0, -0.0, 1.0, -2.5, 0.1, 5e-324, 1.7976931348623157e308, 2.0**53, 2.0**52 + 0.5, 1e-300, -1e22, 3e10]: print(x.as_integer_ratio(), x.is_integer(), x.conjugate())
random.seed(2)
for _ in range(200):
    f = random.uniform(-1, 1) * 2.0 ** random.randrange(-1070, 1000); print(f.as_integer_ratio())
for x in [float("inf"), float("nan")]:
    try: x.as_integer_ratio()
    except (ValueError, OverflowError) as e: print(type(e).__name__, e)
    print(x.is_integer())
import math
class A:
    def __floor__(self): return 1
    def __ceil__(self): return 2
    def __trunc__(self): return 3
    def __float__(self): return 6.25
class B:
    def __float__(self): return -2.5
print(math.floor(A()), math.ceil(A()), math.trunc(A()), math.sqrt(A()), math.floor(B()), math.ceil(B()), math.fabs(B()))
