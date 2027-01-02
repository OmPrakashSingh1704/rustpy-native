def make():
    n = 0
    class C:
        def get(self): return n
    c = C()
    n = 5
    return c
print(make().get())

def app(debug=False):
    routes = []
    count = 0
    class Handler:
        def add(self, name):
            nonlocal count
            count += 1
            routes.append(name)
            if debug: print("added", name, count)
        def total(self): return count
    h = Handler()
    h.add("a")
    count += 10
    debug = True
    h.add("b")
    for i in range(2):
        class Inner:
            def where(self): return i
        print(Inner().where())
    return h, routes
h, r = app()
print(h.total(), r)
h2, r2 = app()
print(h2.total(), h.total())
def later():
    class N:
        def child(self): return make()
        def name(self): return label(1)
    def make(): return "made"
    label = lambda x: "L" + str(x)
    n = N()
    return n.child() + n.name()
print(later())
