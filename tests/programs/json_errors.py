import json
from json import JSONDecodeError, loads

wrong = [
    "", " ", "[", "[1", "[1,", "[1,]", "[1 2]", "[,]", "]", "{", "{1", '{"a"', '{"a" 1}', '{"a":', '{"a":}', '{"a":1', '{"a":1,', '{"a":1,}',
    '{"a":1 "b"', '{"a":1, x', "tru", "nul", "-", "+1", ".5", "1.", "1e", "01", "1 2", "NaN1", "-Inf", "'a'", '"abc', '"a\\', '"a\\"', '"\\x"',
    '"\\u12"', '"\\u12g4"', '"\\ud83d\\u12"', '"a\tb"', '"é\n"', "[1,\n 2,\n é]", '["é😀", x]', "/* */", "\ufeff1",
]
for source in wrong:
    try:
        print(loads(source))
    except JSONDecodeError as error:
        print(json.dumps(source), "-", error, "|", error.msg, error.pos, error.lineno, error.colno, error.doc == source)

try:
    loads("[1,\n 2,\n x]")
except ValueError as error:
    print(type(error).__name__, isinstance(error, JSONDecodeError), repr(error), error.args)
try:
    loads("1" * 5000)
except ValueError as error:
    print(type(error).__name__, error)
for value in (5, None, [1]):
    try:
        loads(value)
    except TypeError as error:
        print(error)
