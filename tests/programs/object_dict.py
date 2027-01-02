class P:
    kind = "p"
    def __init__(self, x, y): self.x = x; self.y = y
p = P(1, 2)
print(p.__dict__)
print(p.__dict__["x"], "y" in p.__dict__, "kind" in p.__dict__, p.__dict__.get("z"), p.__dict__.get("z", 5))
p.z = 9
print(p.__dict__, list(p.__dict__), len(p.__dict__))
for k, v in p.__dict__.items(): print(k, v)
class Q:
    def __init__(self, **kw): self.__dict__.update(kw)
    def __eq__(self, other): return self.__dict__ == other.__dict__
    def __repr__(self): return "Q(" + ", ".join(f"{k}={v!r}" for k, v in sorted(self.__dict__.items())) + ")"
q = Q(a=1, b=2)
print(q, q.a + q.b, q == Q(a=1, b=2), q == Q(a=1, b=3))
class M:
    def __init__(self): self.n = 1; self.s = "a"; self.l = [1, 2]
print(M().__dict__)
try: p.__dict__["nope"]
except KeyError as e: print("KeyError", e)

import json
class Config:
    host = "localhost"
    port = 80
    def __init__(self, text):
        for key, value in json.loads(text).items():
            if hasattr(self, key): setattr(self, key, value)
c = Config('{"host": "example.org", "port": 8080, "x": 1}')
print(c.host, c.port)
class Serial:
    def to_json(self): return json.dumps(self.__dict__, sort_keys=True)
class Pt(Serial):
    def __init__(self, x, y): self.x = x; self.y = y
class Person(Serial):
    def __init__(self, name, age): self.name = name; self.age = age
print(Pt(1, 2).to_json(), Person("A", 3).to_json())
class Rep:
    def __repr__(self):
        items = ", ".join(f"{k}={v!r}" for k, v in self.__dict__.items())
        return f"{self.__class__.__name__}({items})"
class R1(Rep):
    def __init__(self): self.a = 1; self.b = [1.5]
class R2(R1):
    def __init__(self): super().__init__(); self.c = "x"
print(R1(), R2())
p = Pt(1, 2)
p.__dict__.update({"x": 7})
p.__dict__.update(y=8)
print(p.x, p.y)
q = Pt(0, 0); q.__dict__.update(p.__dict__); print(q.to_json())
