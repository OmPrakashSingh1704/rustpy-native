# Only the value of a SystemExit is read here, so other arguments keep the types
# that they have.


class AppError(Exception):
    def __init__(self, *rest, code=5):
        super().__init__("b", *rest)
        self.number = code


class HTTPError(Exception):
    def __init__(self, status, args):
        self.code = status
        self.value = args


def results():
    yield 1
    return {"r": [1]}


gen = results()
next(gen)
try:
    next(gen)
except StopIteration as e:
    print(repr(e), e)
try:
    raise AppError(1, 2, code=7)
except AppError as e:
    print(repr(e), e, e.number)
for key in [2.5, 3.5]:
    try:
        print({1.5: 2}[key])
    except KeyError as e:
        print(repr(e), e)
try:
    print({(1, 2): 2}[(3, 4)])
except LookupError as e:
    print(repr(e), e, [e])
try:
    raise HTTPError(404, "x")
except HTTPError as e:
    print(repr(e), e.code, e.value)
for status in [3, 4]:
    try:
        raise SystemExit(status)
    except SystemExit as e:
        print(repr(e), e.code)
try:
    raise SystemExit("text")
except SystemExit as e:
    print(repr(e), e.code)
