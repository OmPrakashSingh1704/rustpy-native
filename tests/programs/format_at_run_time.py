# Formats that are not written in the call, with attributes and __format__.
import datetime
from datetime import date


def show_format_errors_all():
    class P:
        def __init__(self): self.x = 3; self.d = {"k": 1, 5: 2}; self.l = [1, 2]
        def m(self): pass
        @property
        def pr(self): return "prop"
    def t(f, *a, **k):
        try: print(f.format(*a, **k))
        except Exception as e: print(type(e).__name__, e)
    p = P()
    for f in ["{0.x}", "{0.d[k]}", "{0.d[5]}", "{0.l[1]:>4}", "{0.l[7]}", "{0.l[a]}", "{0.d[zz]}", "{0.q}", "{0.x.y}", "{0.pr!r:>8}", "{.x} {.x}", "{0.x} {}", "{} {0.x}", "{0.}", "{0[}", "{0.l[]}", "{0.l[1]x}", "{", "}", "{0!z}", "{0!r", "{0.x!}", "{0.x:{w}}", "{0.x:{1}}", "{{{0.x}}}", "{5.x}", "{name}", "{0.x:d}", "{0.x:>{1}}", "{0.x:q}", "{0.__class__.__name__}", "{0.x!a}", "{0.pr.real}"]:
        print(f, end=" -> ")
        t(f, p, 5)


show_format_errors_all()


def show_format_kw():
    class P:
        def __init__(self, n): self.n = n
        def __repr__(self): return f"P({self.n})"
    def go(f, **k): return f.format(**k)
    print(go("{a.n} {b}", a=P(1), b=2), go("{a}", a=P(2)), go("{a!r:>6}|{b:<3}|", a=P(3), b="x"))
    rows = [P(1), P(2)]
    f = "{.n}"
    print([f.format(r) for r in rows], "-".join(map(f.format, rows)) if False else "")
    f2 = "{x[0].n} {y[k].n}"
    print(f2.format(x=rows, y={"k": P(9)}), f2.format_map({"x": rows, "y": {"k": P(8)}}) if False else "")


show_format_kw()


def show_format_custom_class_nested():
    class M:
        def __init__(self, v): self.v = v
        def __format__(self, s): return f"<{self.v}|{s}>"
    class N(M): pass
    f = "{:a} {:b}"
    print(f.format(M(1), N(2)), f.format(M(1), 5))
    for v in [M(1), 5, "q", None]: print("{}".format(v), f"{v}", format(v), format(v, ""))
    x = None
    print(f"{x}", format(x), "{}".format(x), format(x, ""))
    try: print(format(x, "3"))
    except TypeError as e: print(e)
    def opt(b): return M(7) if b else None
    for b in (True, False): print(f"{opt(b)}", "{}".format(opt(b)), str(opt(b)) if not b else "")
    try: print(f"{opt(False):>3}")
    except TypeError as e: print(e)
    def spec(v, s): return format(v, s)
    print(spec([1], ""), spec({"a": 1}, ""), spec(5, ">3"))
    try: spec([1], "3")
    except TypeError as e: print(e)


show_format_custom_class_nested()


def show_format_log_like():
    class Rec:
        def __init__(self, level, msg): self.level = level; self.msg = msg
    class Formatter:
        def __init__(self, f): self.f = f
        def format(self, r): return self.f.format(r=r, n=3)
    print(Formatter("{r.level:<7}|{r.msg}|{n:03d}").format(Rec("INFO", "hi")))
    f = "{0:%Y}-{0.month:02} {1:.2f}"
    print(f.format(datetime.date(2020, 3, 4), 1.5))


show_format_log_like()


def show_format_nested_var():
    class P:
        def __init__(self, v): self.v = v
    f = "{0.v.v[1]} {0.v.v[1]:>3}"
    print(f.format(P(P([1, 2]))))
    f = "{0:%Y-%m} {0.year}"
    print(f.format(date(2020, 3, 4)))


show_format_nested_var()
