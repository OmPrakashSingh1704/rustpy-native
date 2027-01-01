import binascii, itertools
for n in range(0, 5):
    for t in itertools.product("A= ", repeat=n):
        s = "".join(t)
        for strict in [False, True]:
            try: print(s, binascii.a2b_base64(s, strict_mode=strict))
            except binascii.Error as e: print(s, e)
