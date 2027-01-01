import hashlib, random
names = ["md5", "sha1", "sha224", "sha256", "sha384", "sha512", "sha3_224", "sha3_256", "sha3_384", "sha3_512"]
for name in names:
    h = hashlib.new(name, b"hello"); print(h.name, h.digest_size, h.block_size, h.hexdigest(), len(h.digest()))
    c = h.copy(); c.update(b" world"); print(h.hexdigest()[:9], c.hexdigest())
print(hashlib.md5().hexdigest(), hashlib.sha256(b"a").hexdigest(), hashlib.sha1(b"abc").hexdigest(), hashlib.sha512(b"x" * 1000).hexdigest(), hashlib.sha3_256(b"x" * 1000).hexdigest(), hashlib.sha384(b"").hexdigest(), hashlib.sha224(b"q").hexdigest())
for name in names:
    for n in range(0, 300, 23): print(hashlib.new(name, bytes([i % 251 for i in range(n)])).hexdigest())
random.seed(2)
for _ in range(100):
    name = random.choice(names); h = hashlib.new(name)
    for _ in range(random.randrange(6)): h.update(bytes([random.randrange(256) for _ in range(random.randrange(300))]))
    print(h.hexdigest())
for f in [lambda: hashlib.md5("a").name, lambda: hashlib.new("nope").name]:
    try: print(f())
    except (TypeError, ValueError) as e: print(type(e).__name__, e)
m = hashlib.sha256(); m.update(bytearray(b"ab")); print(m.hexdigest())
