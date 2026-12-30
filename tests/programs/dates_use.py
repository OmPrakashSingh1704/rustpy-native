# Generated dates, and typical programs that use datetime.
import datetime
import datetime as dt
from datetime import timedelta as td
import random
random.seed(5)
total = 0
for i in range(300):
    n = random.randint(693596, 3652059)
    d = datetime.date.fromordinal(n)
    x = datetime.datetime(d.year, d.month, d.day, random.randrange(24), random.randrange(60), random.randrange(60), random.randrange(1000000))
    line = x.strftime("%Y %m %d %j %U %W %G %V %u %w %y %I %p %A") + str(d.isocalendar()[0]) + str(x.isoweekday()) + repr(x)
    assert datetime.date(d.year, d.month, d.day).toordinal() == n and datetime.datetime.fromisoformat(x.isoformat()) == x
    assert datetime.datetime.strptime(x.strftime("%Y-%m-%d %H:%M:%S.%f"), "%Y-%m-%d %H:%M:%S.%f") == x
    for c in line: total = (total * 31 + ord(c)) % 1000000007
    s = td(random.randint(-1000, 1000), random.uniform(-1e5, 1e5), random.randint(-5, 5)) * random.uniform(-3, 3)
    line = str(s) + repr(s / 7) + repr(s / 0.3) + repr(s // 3) + str(s.total_seconds())
    for c in line: total = (total * 31 + ord(c)) % 1000000007
print(total)
class Event:
    def __init__(self, name, when): self.name = name; self.when = when
    def left(self, now): return (self.when - now).days
events = [Event("b", dt.datetime(2025, 5, 1)), Event("a", dt.datetime(2025, 1, 1, 12))]
events.sort(key=lambda e: e.when)
print([(e.name, e.left(dt.datetime(2024, 12, 1))) for e in events])
def between(a, b):
    while a <= b:
        if a.weekday() < 5: yield a
        a += td(days=1)
print([f"{x:%a %d}" for x in between(dt.date(2024, 5, 30), dt.date(2024, 6, 4))])
birth = dt.date(1990, 6, 15); today = dt.date(2024, 6, 14)
print(today.year - birth.year - ((today.month, today.day) < (birth.month, birth.day)))
t = td()
for x in [td(minutes=5), td(minutes=50, seconds=30)]: t += x
print(t, t.total_seconds() / 60, "%s|%r" % (t, t), dt.UTC, dt.MINYEAR)
print(sorted({dt.date(2024, 1, 2): 1, dt.date(2024, 1, 1): 2}.items()))
when: dt.datetime | None = None
print(when); when = dt.datetime(2024, 1, 1); print(when.isoformat())
print(dt.datetime(2024, 1, 1) < dt.datetime(2024, 1, 2) < dt.datetime(2024, 1, 3), dt.time(23, 59).replace(minute=0), td(1) > td(0), td(hours=25) == td(days=1, hours=1))
u = dt.datetime(2024, 1, 31)
def add_month(d): return d.replace(year=d.year + d.month // 12, month=d.month % 12 + 1, day=1)
print(add_month(u), add_month(dt.datetime(2024, 12, 5)), dt.datetime.combine(dt.date(2024, 1, 1), dt.time.min), dt.timezone.max)
for bad in (lambda: td(days=10**10), lambda: td(1) / 0, lambda: td(1) // td(0), lambda: dt.timezone(td(2)), lambda: dt.datetime(2024, 1, 1, 24), lambda: dt.date.fromisocalendar(2021, 53, 1)):
    try: print(bad())
    except (ValueError, OverflowError, ZeroDivisionError) as e: print(type(e).__name__, e)
