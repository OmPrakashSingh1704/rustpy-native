import random, textwrap
from textwrap import dedent, indent, shorten, fill, wrap
text = "The quick brown fox jumped over the lazy dog. It's a well-known story -- told by many--and a state-of-the-art one."
print(wrap(text, 20), wrap(text, 30, break_on_hyphens=False), fill(text, width=40, initial_indent="* ", subsequent_indent="  "))
print(shorten(text, 30), shorten(text, width=25, placeholder="..."), wrap(text, 30, max_lines=2), wrap("", 5), wrap("   ", 5))
print(repr(dedent("\n    a\n      b\n\n   \n    c\n")), repr(dedent("\ta\n\t b")), repr(dedent("  a\n b")))
print(repr(indent("a\n\n b\nc", "> ")), repr(indent("a\n\nb", "+ ", lambda line: True)))
print(textwrap.TextWrapper(width=12, fix_sentence_endings=True).wrap("Hi there. You are. ok! no?  x"))
for bad in [0, 3]:
    try: print(wrap("abc def", bad, max_lines=1))
    except ValueError as e: print(e)
random.seed(5)
parts = ["a", "bb", "word", "longerword", "well-known", "--opt", "-x", "a--b", "x-1", "ab-cd-ef", " ", "  ", "\t", "\n", "end.", "why?", "foo---bar", "(a-b)", "ab-", "-", "--", "né-né", "3-4", "\"Hi-there\"", "a_b-cc", "aa-b", ".--c"]
for i in range(150):
    t = "".join([random.choice(parts) + random.choice(["", " ", " ", " "]) for _ in range(random.randrange(12))])
    w = random.randrange(1, 25)
    a, b, c, d, e, f = [random.random() < 0.5 for _ in range(6)]
    try:
        print(i, repr(t), w, a, b, c, d, e, f, wrap(t, w, expand_tabs=a, replace_whitespace=b, break_long_words=c, drop_whitespace=d, break_on_hyphens=e, fix_sentence_endings=f))
        print(wrap(t, w, max_lines=random.randrange(1, 4), initial_indent=" " * random.randrange(3), break_long_words=c, drop_whitespace=d))
    except ValueError as error: print(error)
import textwrap, random
for w in ["a--b",".--c","-a--b","(--b","a!--b","a)--b","é--b","1--2","a--(","a--b--c","ab-cd--ef","a-b--c","x-1","ab-c","a-bc","abc-d-ef","ab-c1","ab-1c","(ab-cd","ab-cd-","--ab-cd","ab-c-de","ab-.cd","a-b-c","aa-bb--","x--y-zz-ww","ab-cd/ef-gh","abc-de-f","ab-cde-f","12-ab-cd","ab12-cd","ab-c-d-ef"]:
    for n in (2, 5): print(w, textwrap.wrap(w, n), textwrap.wrap(w, n, break_long_words=False))
random.seed(8)
for i in range(150):
    t = "".join([random.choice("ab1-- .(!") for _ in range(random.randrange(14))])
    w = random.randrange(1, 9)
    print(repr(t), textwrap.wrap(t, w), textwrap.wrap(t, w, break_long_words=False, drop_whitespace=False))
