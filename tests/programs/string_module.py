import string
from string import Template
for t in [string.ascii_letters, string.digits, string.hexdigits, string.octdigits, string.punctuation, string.whitespace, string.printable]: print(repr(t))
print(string.capwords("hello  big world"), string.capwords("a-b c-d", "-"))
t = Template("$who owes ${amount}x $$5, $who")
print(t.substitute(who="Tim", amount=3), t.substitute({"who": "A", "amount": "b"}), t.safe_substitute(who="x"), t.template, t.is_valid(), t.get_identifiers())
print(t.substitute({"who": "A", "amount": "b"}, who="kw"), t.safe_substitute({"amount": 1}), Template("$1 ${a $").safe_substitute(a=1), Template("${a").is_valid())
for bad in ["ab\n $1", "$", "x ${a b}", "$missing"]:
    try: print(Template(bad).substitute(a=1))
    except (ValueError, KeyError) as e: print(type(e).__name__, e)
