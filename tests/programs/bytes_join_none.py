# bytes.join() of items that can be None: a TypeError where one is None
d = {"a": b"x", "b": b"yz"}
items = [d.get("a"), b"-", d.get("b")]
print(b",".join(items), b"".join(items))
print(b"+".join([d.get(k) for k in "ab"]))
print(b" ".join(d.get(k) for k in "ba"))
for keys in ["ab", "ac", "ca", ""]:
    try:
        print(b"/".join([d.get(k) for k in keys]))
    except TypeError as e:
        print("TypeError:", e)
