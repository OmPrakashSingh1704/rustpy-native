# Templates, and searches in a part of a text.
import re

PATTERNS = ["(a)(b)?", "(?P<n>a+)|(?P<m>b)", "x*", r"\b", r"(\w)(\d)", "^a", "a$", "(?<=a)b", "é", ""]
TEMPLATES = [r"\1", r"[\2]", r"\g<0>\g<0>", r"\g<n>-", r"\g<02>", r"\\\n", r"\0\07\101", r"\400", r"\12", r"\g<>", r"\g<x y>", r"\&é", r"\q", ""]
TEXTS = ["", "aab", "ab a1", "éaéb", "bxxa\n"]
for pattern in PATTERNS:
    p = re.compile(pattern)
    for text in TEXTS:
        for template in TEMPLATES:
            try:
                print(repr(p.subn(template, text)), repr(p.sub(template, text, 1)), end=" ")
            except (re.error, IndexError) as e:
                print(type(e).__name__, e, end=" ")
        print()
        for pos, end in [(0, 9), (1, 3), (2, 2), (3, 1), (-1, 4), (9, 9)]:
            m = p.search(text, pos, end)
            print(repr(m), m and (m.pos, m.endpos, m.lastindex, m.lastgroup), [x.span() for x in p.finditer(text, pos, end)], end=" ")
        print()
