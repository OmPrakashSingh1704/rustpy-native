"""f-strings and format()."""
name, n, x = "Ann", 42, 3.14159
print(f"hello {name}, {n} {x} {True} {None} {[1, 2]} {(1, 'a')} {{literal}} {{{n}}}")
print(f"{n + 1}{name.upper()}{len(name) * 2}" "tail" f" {name}" 'x', f"", f"plain", f"{'nested ' + f'{n}'}")
print(f"{x:.2f}|{x:8.3f}|{x:<8.1f}|{x:^9.2f}|{x:+.0f}|{x:08.2f}|{x:e}|{x:.3g}|{x:%}|{x:.1%}|{x:10}|{x:.3}")
print(f"{n:5}|{n:<5}|{n:^5}|{n:05}|{n:+}|{n: }|{n:x}|{n:#x}|{n:X}|{n:b}|{n:#010b}|{n:o}|{n:c}|{n:.1f}|{n:*^9}")
print(f"{1234567:,}|{1234567.891:,.2f}|{1234567:_}|{-1234:012,}|{16777215:_x}|{1e10:,}|{-5:=+6}|{5:e}")
print(f"{name:6}|{name:>6}|{name:^7}|{name:.2}|{name:*<6}|{name:-^9.1}|{'é':>3}|{True:5}|{True}|{False:d}")
width, precision = 10, 3
print(f"{x:{width}.{precision}f}|{name:>{width}}|{x:{'<'}{width}}|{n:{'0' + str(5)}}")
print(f"{name!r}|{name!s}|{name!r:>8}|{str([name]):>10}")
print(f"{n=}|{name=}|{x=:.2f}|{n + 1 = }|{name=!s}|{ n = }")
print(f'''multi
{name}
  {
    n
  }''')
print(rf"\d{n}\{n}", f"\t{n}\x41\{{", f"{n!r}", f"{ {'a': 1}['a'] }", f"{'a' if n > 1 else 'b'}", f"{n if n else 0:>4}")
print(f"{n != 42} {n == 42} {n >= 1}")
print(f"{'quote' + "s"} {name[0]} {name[1:]} {', '.join([f'{i}:{c}' for i, c in enumerate(name)])}")
print(f"{0.1 + 0.2} {1e100} {1e16:.0f} {2.5:.0f} {3.5:.0f} {0.125:.2f} {1e-7} {-0.0:.1f} {-0.0:z.1f} {float(3)}")
print(f"{100.0:.3} {1e5:g} {123456789.0:g} {0.0001:g} {0.00001:g} {1.0:#g} {5.0:.0f} {5.0:#.0f} {1.5e300:.3e}")
print(format(3.14159, ".3f"), format(n, "06"), format(name, ">5") + "!", format(n, ""), repr(name), repr(1.5) + repr([name]))
s = ""
for i in range(5):
    s += f"{i},"
print(s, f"{s}{s}", len(f"{s:>30}"), f"{1, 2}", f"{n:>{4}}")
rows = [("apple", 3, 0.5), ("kiwi", 12, 0.25)]
for fruit, count, price in rows:
    print(f"{fruit:<8}{count:>4}{price:>8.2f}{count * price:>10.3f}")
state = "old" + str(1)

def change():
    global state
    state = "new" + str(2)
    return 7

print(f"{state} {change()} {state} {change():{state[3]}} {state!r}")
table = {f"key{i}": f"{i * i:03d}" for i in range(4)}
print(table, table[f"key{2}"])
