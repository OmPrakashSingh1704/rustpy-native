# ChainMap of a defaultdict and a dict: a missing key in the defaultdict gets a value
from collections import ChainMap, defaultdict

groups = ChainMap(defaultdict(list), {"k": [1]})
print(groups["k"], groups["new"], groups.maps, len(groups), list(groups))
groups["new"].append(5)
print(groups.maps, groups.get("other"), "other" in groups)
plain = ChainMap(defaultdict(None, {"x": [1]}), {"y": [2]})
print(plain["y"], plain["x"])
try:
    plain["z"]
except KeyError as e:
    print("KeyError", e)
