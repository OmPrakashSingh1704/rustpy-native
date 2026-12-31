# print(*values, **options) checks its options in the order of CPython
class Out:
    def write(self, text):
        print("write", repr(text))

    def flush(self):
        print("flushed")


for options in [{"x": 1}, {"sep": 1}, {"end": 2.5}, {"file": 3}, {"end": 1, "sep": 2},
                {"file": 3, "sep": 4}, {"sep": "-", "x": 1}, {"flush": 0}, {"sep": None, "end": None}]:
    try:
        print("a", "b", **options)
    except (TypeError, AttributeError) as error:
        print(type(error).__name__, error)
out = Out()
for options in [{"sep": "+", "flush": True}, {"end": "!\n"}, {"flush": False, "sep": ""}]:
    print("a", "b", file=out, **options)
