# uuid
import uuid
u = uuid.UUID("12345678123456781234567812345678")
print(u, repr(u), u.hex, u.int, u.urn, u.version, u.variant, u.fields, u.bytes, u.bytes_le)
print(uuid.uuid5(uuid.NAMESPACE_DNS, "python.org"), uuid.uuid3(uuid.NAMESPACE_URL, "x"))
a, b = uuid.uuid4(), uuid.uuid4(); print(a == b, a.version, len(str(a)), a.variant == uuid.RFC_4122, uuid.uuid1().version)
print(uuid.UUID(int=5), uuid.UUID(bytes=b"\x01" * 16), u < uuid.UUID(int=5), {u: 1}[uuid.UUID(u.hex)], sorted([u, uuid.UUID(int=1)])[0])
try: uuid.UUID("zz")
except ValueError as e: print(e)

# secrets
import secrets
print(len(secrets.token_hex(8)), len(secrets.token_bytes(5)), len(secrets.token_urlsafe(16)), secrets.compare_digest("a", "a"), secrets.randbelow(1), secrets.choice([7]))
print(len(secrets.token_hex()), secrets.randbits(3) < 8)

# queue
import queue
q = queue.Queue(); q.put(1); q.put(2); print(q.get(), q.qsize(), q.empty(), q.full()); q.task_done()
p = queue.PriorityQueue()
for x in (3, 1, 2): p.put((x, str(x)))
print([p.get() for _ in range(3)])
l = queue.LifoQueue(maxsize=2); l.put("a"); l.put("b"); print(l.full(), l.get())
try: q.get_nowait(); q.get_nowait()
except queue.Empty as e: print("empty", repr(e))
l.put("c")
try: l.put_nowait("d")
except queue.Full: print("full")
s = queue.SimpleQueue(); s.put([1]); print(s.get(), s.empty())
try: s.get(timeout=0.01)
except queue.Empty: print("timed out")

# difflib
import difflib
a = "one\ntwo\nthree\nfour\n".splitlines(True); b = "one\n2\nthree\nfour and\nfive\n".splitlines(True)
print("".join(difflib.ndiff(a, b))); print("".join(difflib.unified_diff(a, b, "a", "b"))); print("".join(difflib.context_diff(a, b, "a", "b", n=1)))
s = difflib.SequenceMatcher(None, "abcd xyz", "bcd yza"); print(s.ratio(), s.quick_ratio(), s.real_quick_ratio(), s.get_opcodes(), s.find_longest_match())
print(s.get_matching_blocks()); print(difflib.get_close_matches("appel", ["ape", "apple", "peach", "puppy"]))
print(difflib.SequenceMatcher(lambda x: x == " ", [1, 2, 3], [2, 3, 4]).ratio()); print(list(difflib.restore(difflib.ndiff(a, b), 1)) == a)
for g in difflib.SequenceMatcher(None, a, b).get_grouped_opcodes(1): print(g)

# child
import subprocess, sys
r = subprocess.run("echo out", shell=True, capture_output=True, text=True); print(r.stdout.strip(), r.returncode)
