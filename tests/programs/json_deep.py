import json


# Very deep
def nested(depth):
    value = json.loads("[]")
    for _ in range(depth):
        value = [value]
    return value


deep = nested(2900)
print(len(repr(deep)), len(json.dumps(deep)), deep == nested(2900), json.loads(json.dumps(deep)) == deep)
deep = nested(50000)
for run in (lambda: repr(deep), lambda: str(deep == nested(50000)), lambda: json.dumps(deep)):
    try:
        run()
    except RecursionError as error:
        print(error)
for source in ("[" * 100000, '{"a":' * 100000):
    try:
        json.loads(source)
    except RecursionError as error:
        print(error)
