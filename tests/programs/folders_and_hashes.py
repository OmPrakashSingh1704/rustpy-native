# temp
import tempfile, os
with tempfile.NamedTemporaryFile("w+", suffix=".txt", delete=False) as f:
    f.write("one\ntwo\n"); f.flush(); f.seek(0); print(f.read(), f.closed, f.name.endswith(".txt"), os.path.exists(f.name)); n = f.name
print(f.closed, os.path.exists(n)); os.remove(n)
with tempfile.NamedTemporaryFile() as g:
    g.write(b"abc"); g.seek(0); print(g.read(), os.path.exists(g.name)); n = g.name
print(os.path.exists(n), tempfile.gettempprefix())
with tempfile.NamedTemporaryFile(mode="w", prefix="zz", delete_on_close=False) as h:
    print("x", file=h.file); h.close(); print(open(h.name).read(), os.path.basename(h.name)[:2])
print(os.path.exists(h.name))

# hash
import hashlib, io
print(hashlib.pbkdf2_hmac("sha256", b"password", b"salt", 1000).hex(), hashlib.pbkdf2_hmac("sha1", b"p"*100, b"s", 3, 50).hex())
print(hashlib.file_digest(io.BytesIO(b"abc" * 1000), "sha256").hexdigest(), hashlib.file_digest(io.BytesIO(b"abc"), hashlib.md5).hexdigest())

# chainmap
from collections import ChainMap
c = ChainMap({"a": 1}); print(c.new_child(x=9), c.new_child({"q": 2}, x=9), c.new_child())

# pp od
from collections import OrderedDict, defaultdict, Counter
from pprint import pprint, pformat
o = OrderedDict([("b" * 20, 1), ("a" * 30, 2), ("c" * 30, [1, 2])]); pprint(o); pprint(OrderedDict(a=1, b=2)); pprint({"x": OrderedDict(z=1)})
d = defaultdict(int, {"b": 1, "a": 2}); pprint(d); pprint(defaultdict(int, {"b" * 40: 1, "a" * 40: 2})); pprint(Counter("aabbb"))

# sizes
def f(n): return bytes(n)
n = 3
print(bytes(8 - n), bytes(n), f(n), bytes(True), len(bytes(n * n)), bytearray(8 - n), f(n + 1))
for v in (-1, 2**70, 2**62):
    try: bytes(v); print("ok")
    except (ValueError, OverflowError, MemoryError) as e: print(type(e).__name__)
def big(x): return bytes(x - 2**64)
print(big(2**64 + 3))
