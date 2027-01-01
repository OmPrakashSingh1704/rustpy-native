# Several functions pass the type on, so that the keys get it in a later round.
def first(n):
    return second(n) if n else {1}
def second(n):
    return third(n)
def third(n):
    return {"a", 2}
def missing(s, key):
    try:
        s.remove(key)
    except KeyError as e:
        print(type(e.args[0]).__name__, e.args[0] == key)
keys = {frozenset([1])}
missing(keys, frozenset([4]))
def widen():
    keys.add(frozenset(fourth()))
def fourth():
    return fifth()
def fifth():
    return first(1)
widen()
