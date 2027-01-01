import operator
from operator import itemgetter, add, mul
from functools import reduce
print(reduce(mul, [1, 2, 3, 4]), reduce(operator.or_, [1, 2, 4]), add("a", "b"), operator.truediv(1, 2), operator.pow(2, 10), operator.mod(7, 4))
print(operator.lt(1, 2), operator.eq("a", "a"), operator.not_([]), operator.truth([1]), operator.neg(5), operator.invert(5), operator.is_(None, None))
rows = [("b", 2), ("a", 3), ("c", 1)]
print(sorted(rows, key=itemgetter(1)), sorted(rows, key=itemgetter(0)), max(rows, key=itemgetter(1)), list(map(itemgetter(0), rows)))
print(itemgetter(0, 2)([5, 6, 7]), itemgetter("x")({"x": 1}), itemgetter("x", "y")({"x": 1, "y": 2}), sorted(rows, key=itemgetter(1, 0)))
d = {"a": 1}
operator.setitem(d, "b", 2); operator.delitem(d, "a"); print(d, operator.getitem([1, 2], 1), operator.contains([1], 1), operator.countOf([1, 1, 2], 1), operator.indexOf([1, 2], 2), operator.iadd(1, 2), operator.concat([1], [2]))
ops = {"+": operator.add, "-": operator.sub, "*": operator.mul}
for o in "+-*": print(ops[o](6, 3))
