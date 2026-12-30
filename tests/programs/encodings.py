# Encodings of strings


def attempt(label, action):
    try:
        print(label, "->", repr(action()))
    except (ValueError, LookupError, TypeError) as e:
        print(label, "!!", type(e).__name__, e)


MARKED = ["utf-8-sig", "utf-16", "utf-16-le", "utf-16-be", "utf-32", "utf-32-le", "utf-32-be"]
SIMPLE = ["utf-8", "ascii", "latin-1", "cp1252", "cp437", "cp850", "iso8859-15", "koi8-r", "mac-roman"]

for text in ["a\u2713\u2713b\u20ac", "\U0001f600x\u00e9"]:
    for encoding in MARKED + SIMPLE:
        for errors in ["strict", "ignore", "replace", "backslashreplace", "xmlcharrefreplace"]:
            attempt(encoding + " " + errors, lambda: text.encode(encoding, errors))
for data in [b"a\x81\x8db", b"\xe2\x82z\xff", b"\xe2\x82", b"a\x00\x00\xd8b\x00", b"a\x00\x00\xdcb\x00", b"a\x00\x00\xd8", b"\x00\x00\x11\x00", b"\x00\xd8\x00\x00", b"a\x00\x00\x00\x00\x00"]:
    for encoding in MARKED + SIMPLE:
        for errors in ["strict", "ignore", "replace", "backslashreplace"]:
            attempt(encoding + " " + errors, lambda: data.decode(encoding, errors))
attempt("handler", lambda: b"\x81".decode("cp1252", "xmlcharrefreplace"))
names = ["UTF_8", "Latin 1", "ISO-8859-15", "windows-1252", "1252", "cp-1252", "macroman", "UTF16", "utf-16be", "U32", "l9", "latin9", "ibm850", "L2", "cyrillic", "greek", "u8", "x"]
for name in names:
    attempt(name, lambda: "\u00e9\u03b2\u0436".encode(name, "replace"))

# All bytes in the encodings where each one is a character
names = """cp1250 cp1251 cp1252 cp1253 cp1254 cp1255 cp1256 cp1257 cp1258 cp437 cp850 cp852 cp855 cp857 cp858 cp862 cp866
    cp874 iso8859_2 iso8859_3 iso8859_4 iso8859_5 iso8859_6 iso8859_7 iso8859_8 iso8859_9 iso8859_10 iso8859_11 iso8859_13
    iso8859_14 iso8859_15 iso8859_16 koi8_r koi8_u mac_roman mac_cyrillic latin_1 ascii utf_8""".split()
every = bytes(range(256))
for name in names:
    print(name, every.decode(name, "backslashreplace").encode("utf-8"))
