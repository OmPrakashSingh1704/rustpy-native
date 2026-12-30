def f():
    x = 1
    def g():
        nonlocal x
        del x
    g()
    try:
        print(x)
    except NameError as e:
        print(type(e).__name__)
    x = 5
    print(x)
    g()
    try:
        g()
    except NameError as e:
        print(type(e).__name__)
f()
