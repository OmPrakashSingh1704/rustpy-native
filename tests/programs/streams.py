# bytes
import io
b = io.BytesIO(b"abc\ndef\n"); print(b.read(2), b.readline(), b.tell(), list(b), b.read()); b.seek(-3, 2); print(b.read()); b.seek(1); b.write(b"XY"); print(b.getvalue(), b.tell()); b.truncate(2); print(b.getvalue()); b.seek(5); b.write(b"!"); print(b.getvalue()); b.seek(0); print(b.read1(1), b.seek(1, 1), b.write(bytearray(b"qq")), b.getvalue())
n = bytearray(4); c = io.BytesIO(b"xyzuvw"); print(c.readinto(n), n, c.read())
with io.BytesIO() as d: d.write(b"1"); print(d.getvalue())
try: d.getvalue()
except ValueError as e: print(e)

# context
from contextlib import *
import os
class M:
    def __init__(self, n): self.n = n
    def __enter__(self): print("in", self.n); return self.n
    def __exit__(self, k, e, t): print("out", self.n, type(e).__name__); return self.n == "swallow"
with ExitStack() as s:
    print(s.enter_context(M(1)), s.enter_context(M("two"))); s.callback(print, "called", sep="-"); s.push(M("p"))
with ExitStack() as s: s.enter_context(M("outer")); s.enter_context(M("swallow")); raise ValueError("gone")
print("after")
try:
    with ExitStack() as s: s.callback(print, "cb"); raise ValueError("kept")
except ValueError as e: print(e)
s = ExitStack(); s.callback(print, 1); t = s.pop_all(); s.close(); print("closed"); t.close()
class T(ContextDecorator):
    def __enter__(self): print("start"); return self
    def __exit__(self, *a): print("stop"); return False
@T()
def f(x): print("f", x); return x + 1
print(f(1)); 
with T(): print("with")
os.mkdir("dd")
with chdir("dd"): print(os.path.basename(os.getcwd()))
print(os.path.basename(os.getcwd()) == "dd"); os.rmdir("dd")

# base85
import base64, io
d = b"hello \x00\x00\x00\x00    world\xff"
print(base64.b85encode(d), base64.a85encode(d, foldspaces=True, wrapcol=7, adobe=True), base64.z85encode(d), base64.b85decode(base64.b85encode(d)) == d, base64.a85decode(base64.a85encode(d)) == d)
try: base64.b85decode("a b")
except ValueError as e: print(e)
i = io.BytesIO(d * 9); o = io.BytesIO(); base64.encode(i, o); print(o.getvalue()); o.seek(0); q = io.BytesIO(); base64.decode(o, q); print(q.getvalue() == d * 9)
