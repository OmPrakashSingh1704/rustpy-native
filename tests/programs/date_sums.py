from datetime import datetime, timedelta, timezone
import random
random.seed(7)
def tried(day, delta):
    try:
        a = str(day + delta)
    except OverflowError as e:
        a = f"{type(e).__name__}: {e}"
    try:
        b = str(day - delta)
    except OverflowError as e:
        b = f"{type(e).__name__}: {e}"
    return a + " | " + b
zone = timezone(timedelta(hours=5, minutes=30))
days = [datetime(1, 1, 1), datetime(9999, 12, 31, 23, 59, 59, 999999), datetime(1970, 1, 1), datetime(2024, 2, 29, 12, tzinfo=zone), datetime(1969, 12, 31, 23, 59, 59, 999999)]
deltas = [timedelta(0), timedelta(microseconds=1), timedelta(microseconds=-1), timedelta.max, timedelta.min, timedelta(days=3652058), timedelta(days=3652059), timedelta(days=-3652058, seconds=5), timedelta(days=999999999), timedelta(days=366, hours=23, microseconds=999999)]
for day in days:
    for delta in deltas:
        print(day, delta, tried(day, delta))
for i in range(150):
    day = datetime(random.randint(1, 9999), random.randint(1, 12), random.randint(1, 28), random.randint(0, 23), random.randint(0, 59), random.randint(0, 59), random.randint(0, 999999))
    print(tried(day, timedelta(random.randint(-800000, 800000), random.randint(-90000, 90000), random.randint(-2000000, 2000000))))
def made(*a):
    try:
        return str(datetime(a[0], a[1], a[2], a[3], a[4], a[5], a[6]))
    except ValueError as e:
        return str(e)
for y in (0, 1900, 2023, 2024, 10000):
    for m in (0, 2, 4, 12, 13):
        for d in (0, 1, 28, 29, 30, 31, 32):
            print(y, m, d, made(y, m, d, 0, 0, 0, 0))
for t in ((23, 59, 59, 999999), (24, 0, 0, 0), (-1, 0, 0, 0), (0, 60, 0, 0), (0, -1, 0, 0), (0, 0, 60, 0), (0, 0, 0, 1000000), (0, 0, 0, -1)):
    print(made(2024, 2, 29, t[0], t[1], t[2], t[3]))
