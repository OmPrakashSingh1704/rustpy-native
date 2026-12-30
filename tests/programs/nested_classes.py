# Classes in classes, and other statements in a class body.


class Tree:
    class Node:
        count = 0

        def __init__(self, value):
            self.value = value
            self.left = None
            self.right = None
            Tree.Node.count += 1

        def __repr__(self):
            return f"Node({self.value})"

        class Mark:
            color = "red"

    class Empty(Exception):
        pass

    def __init__(self):
        self.root = None

    def add(self, value):
        node = Tree.Node(value)
        if self.root is None:
            self.root = node
            return
        at = self.root
        while True:
            if value < at.value:
                if at.left is None:
                    at.left = node
                    return
                at = at.left
            else:
                if at.right is None:
                    at.right = self.Node(value)
                    return
                at = at.right

    def smallest(self):
        if self.root is None:
            raise Tree.Empty("no items")
        at = self.root
        while at.left is not None:
            at = at.left
        return at


tree = Tree()
try:
    tree.smallest()
except Tree.Empty as error:
    print("empty:", error)
for value in [5, 2, 8, 1, 9]:
    tree.add(value)
print(tree.smallest(), Tree.Node.count, Tree.Node.Mark.color, Tree.Node.__name__, Tree.Node.Mark.__name__)
n = Tree.Node(3)
print(isinstance(n, Tree.Node), isinstance(tree, Tree), type(n).__name__)


class Config:
    """Settings."""
    x = y = 3
    a, b = 1, 2.5
    names: list[str] = []
    size: int
    for i in range(3):
        names.append(f"n{i}")
    if x > 2:
        mode = "big"
    else:
        mode = "small"
    total = x + y
    x += 10
    squares = [k * k for k in range(4)]
    try:
        value = int("12")
    except ValueError:
        value = 0
    print("body", x, y, total, mode)

    class Inner:
        z = 7

    inner = Inner()
    del i

    def helper(v):
        return v + 1

    made = helper(4)


print(Config.x, Config.y, Config.a, Config.b, Config.names, Config.mode, Config.total)
print(Config.squares, Config.value, Config.inner.z, Config.made)


class Child(Tree):
    class Node(Tree.Node):
        def __repr__(self):
            return f"<{self.value}>"


c = Child()
c.add(4)
c.add(6)
print(c.root, c.root.right, Child.Node(1), Child.Empty("x"))


class Color:
    RED = 1
    GREEN = 2

    class Meta:
        ordering = ["RED", "GREEN"]


print(Color.RED | Color.GREEN, Color.Meta.ordering)
