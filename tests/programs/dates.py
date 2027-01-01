# datetime
from datetime import datetime, date, time, timedelta, timezone
d = date(2024, 2, 29)
print(d, repr(d), d.weekday(), d.isoweekday(), d.toordinal(), d + timedelta(days=1), d - timedelta(days=60))
print((date(2025, 1, 1) - d).days, d.isocalendar(), d.isocalendar()[1], d.replace(year=2023, day=1), d.strftime("%d/%m/%Y %A %j"))
a = datetime(2024, 12, 31, 23, 59, 58, 123456)
print(a, repr(a), a + timedelta(seconds=2), a.isoformat(), a.date(), a.time(), a.year, a.hour)
print(a - datetime(2024, 1, 1), (a - datetime(2024, 1, 1)).total_seconds(), a > datetime(2024, 1, 1), a == a.replace())
print(a.strftime("%Y-%m-%d %H:%M:%S.%f %y %b %B %a %I %p %U %W %w %V %G %u %% %c %x %X"), f"{a:%H:%M}", f"{d}", f"{a}")
for text, form in [("2024-01-02 03:04:05", "%Y-%m-%d %H:%M:%S"), ("5 Mar 99 11:07 PM", "%d %b %y %I:%M %p"), ("20240305", "%Y%m%d"),
                   ("12/25/2023T01:02:03.5+0530", "%m/%d/%YT%H:%M:%S.%f%z"), ("2024 061", "%Y %j"), ("Monday, January 5 2026", "%A, %B %d %Y"), ("12 AM", "%I %p"), ("1:2", "%H:%M"),
                   ("Thu Feb 29 23:59:58 2024", "%c"), ("02/29/24  1:2:03", "%x %X"), ("%c 13 %I", "%%c %H %%I"), ("5 PM 07:08:09", "%I %p %X"), ("02 29 061", "%m %d %j"),
                   ("2024 9 0", "%Y %U %w"), ("2024-09-7", "%Y-%W-%u"), ("2023 0 Monday", "%Y %W %A"), ("0001 0 0", "%Y %W %w"), ("53 sun", "%U %a"), ("2024 9", "%Y %U"),
                   ("2020-W53-5", "%G-W%V-%u"), ("2025 1 Mon", "%G %V %a"), ("2024 9 2 3", "%Y %U %u %w"), ("2020 53 9 5", "%G %V %U %u")]:
    print(repr(datetime.strptime(text, form)))
for text, form in [("2024", "%Y-%m"), ("2024-13-01", "%Y-%m-%d"), ("2023-02-30", "%Y-%m-%d"), ("2024-01-01x", "%Y-%m-%d"), ("a", "%Q"),
                   ("13/01/24", "%x"), ("7", "%w"), ("0", "%u"), ("54", "%U"), ("54", "%V"), ("2024 53 1", "%G %V %u"), ("2024 0 1", "%G %V %u"), ("2024 1", "%G %V"), ("2024 001", "%G %j"),
                   ("2024 1 1", "%Y %V %u"), ("1 1", "%V %u"), ("0001 0 1", "%Y %W %u"), ("9999 53 5", "%Y %W %u"), ("9999 52 6", "%G %V %u"), ("2024", "%Y %"), ("z", "%z")]:
    try: print(datetime.strptime(text, form))
    except ValueError as e: print(e)
try: datetime.strptime("Thu Feb 29 23:59:58 2024 2024", "%c %Y")
except ValueError: print("ValueError")
except Exception as e: print(str(e)[:30])
t = timedelta(days=1.5, hours=-3, milliseconds=1, microseconds=0.5)
print(t, repr(t), -t, repr(-t), t * 2, t / 3, t // 7, t / timedelta(hours=1), t // timedelta(hours=1), t % timedelta(hours=1), t * 0.1, abs(-t), t.days, t.seconds, t.microseconds)
print(timedelta(), repr(timedelta()), timedelta(weeks=1), timedelta(seconds=0.1 + 0.2), timedelta(-1), sorted([timedelta(2), timedelta(1)]), divmod(timedelta(1), timedelta(hours=7)), bool(timedelta()))
utc = datetime(2024, 5, 6, 7, 8, tzinfo=timezone.utc); ist = timezone(timedelta(hours=5, minutes=30)); named = timezone(timedelta(hours=-3), "BRT")
print(utc, repr(utc), utc.astimezone(ist), repr(utc.astimezone(ist)), utc.astimezone(named).tzname(), utc.astimezone(ist) == utc, utc.timestamp(), ist, timezone.utc, repr(named), utc.utcoffset(), utc.tzinfo)
print(utc.strftime("%z %Z|"), a.strftime("%z %Z|"), utc.replace(tzinfo=None), utc.astimezone(ist).strftime("%z %:z %Z"))
try: print(utc - a)
except TypeError as e: print(e)
try: print(utc < a)
except TypeError as e: print(e)
print(utc == a, time(1, 2), repr(time(1, 2, 3, 4)), time(5) < time(6), time(1, 2).isoformat("seconds"), datetime.combine(d, time(4, 5)), time.fromisoformat("04:05:06.7"))
for text in ["2024-01-02", "2024-01-02T03:04", "2024-01-02 03:04:05.123", "20240102T030405Z", "2024-W05-3", "2024-01-02T03:04:05+05:30", "2024-01-02T03:04:05-00:00", "2024-1-2", "2024-01-02T", "nope", "2024-01-02T25:00", "2024-02-30"]:
    try: print(repr(datetime.fromisoformat(text)))
    except ValueError as e: print(e)
print(date.fromisoformat("2024-01-02"), date.fromordinal(738000), date.fromisocalendar(2020, 53, 7), date.min, date.max, datetime.max, timedelta.max)
for f in [lambda: date(2023, 2, 29), lambda: date(0, 1, 1), lambda: date(2023, 13, 1), lambda: date.max + timedelta(1), lambda: date.today().replace(day=99)]:
    try: print(f())
    except (ValueError, OverflowError) as e: print(type(e).__name__, e)
local = datetime(2024, 7, 1, 12, 30, 15, 250000)
print(datetime.fromtimestamp(local.timestamp()) == local, local.astimezone(timezone.utc).timestamp() == local.timestamp())
print(datetime.fromtimestamp(1700000000.123456, timezone.utc), datetime.fromtimestamp(1700000000, timezone.utc), datetime.fromtimestamp(-1.5, timezone.utc))
for f in [lambda: a < d, lambda: d - a, lambda: timedelta(1) / 0.0, lambda: timedelta(1) % timedelta(0), lambda: d + 1]:
    try: print(f())
    except (TypeError, ZeroDivisionError) as e: print(e)
now = datetime.now(); print((datetime.now() - now) < timedelta(seconds=5), date.today() == now.date(), abs(now.timestamp() - datetime.now(timezone.utc).timestamp()) < 5)
print({date(2024, 1, 1): "a", date(2024, 1, 2): "b"}[date(2024, 1, 2)], len({a, a.replace(), utc}), isinstance(a, date), isinstance(d, datetime), min(d, date(2020, 1, 1)), a.ctime())
days = [d + timedelta(days=i) for i in range(3)]; print([str(x) for x in days], days, max(days), datetime(2024, 1, 1) != datetime(2024, 1, 2))
y, w, k = d.isocalendar(); print(y, w, k)
