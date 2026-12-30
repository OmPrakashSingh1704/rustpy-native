"""Objects that refer to objects: None, lists, trees and graphs."""

class Node:
    def __init__(self, value):
        self.value = value
        self.next = None

class LinkedList:
    def __init__(self):
        self.head = None
        self.size = 0

    def push(self, value):
        node = Node(value)
        node.next = self.head
        self.head = node
        self.size += 1

    def reverse(self):
        previous = None
        current = self.head
        while current is not None:
            following = current.next
            current.next = previous
            previous, current = current, following
        self.head = previous

    def find(self, value):
        node = self.head
        while node:
            if node.value == value:
                return node
            node = node.next
        return None

    def items(self):
        out = []
        node = self.head
        while node is not None:
            out.append(node.value)
            node = node.next
        return out

numbers = LinkedList()
for i in range(6):
    numbers.push(i * i)
print(numbers.items(), numbers.size)
numbers.reverse()
print(numbers.items(), numbers.find(16).next.value, numbers.find(7), numbers.find(7) is None, numbers.find(25).next == None)
long = LinkedList()
for i in range(300000):
    long.push(i)
print(long.size, long.head.value)
long.head = None

class Tree:
    def __init__(self, key):
        self.key = key
        self.left = None
        self.right = None

def insert(tree, key):
    if tree is None:
        return Tree(key)
    if key < tree.key:
        tree.left = insert(tree.left, key)
    elif key > tree.key:
        tree.right = insert(tree.right, key)
    return tree

def walk(tree, out):
    if tree:
        walk(tree.left, out)
        out.append(tree.key)
        walk(tree.right, out)
    return out

def depth(tree):
    return 0 if tree is None else 1 + max(depth(tree.left), depth(tree.right))

def smallest(tree):
    while tree.left is not None:
        tree = tree.left
    return tree

root = None
for key in [50, 30, 70, 20, 40, 60, 80, 30, 65]:
    root = insert(root, key)
keys: list[int] = []
print(walk(root, keys), depth(root), root.left.right.key, smallest(root).key, root.left.left.left)
words = None
for word in "the quick brown fox jumps".split():
    words = insert(words, len(word))
print(walk(words, keys[:1]), depth(None), walk(None, [1][:0]))

class Employee:
    def __init__(self, name, boss):
        self.name = name
        self.boss = boss
        self.reports = []
        if boss is not None:
            boss.reports.append(self)

    def chain(self):
        if self.boss is None:
            return self.name
        return self.name + " < " + self.boss.chain()

    def __repr__(self):
        return f"{self.name}{self.reports}"

ann = Employee("Ann", None)
bob = Employee("Bob", ann)
cy = Employee("Cy", bob)
dee = Employee("Dee", ann)
print(cy.chain(), ann, [bob, None, dee], {"boss": cy.boss, "none": ann.boss}, (ann.boss, 1))
# Break the cycles, which reference counting alone cannot free.
for person in [ann, bob, cy, dee]:
    person.boss = None

best = None
for person in [cy, ann, dee]:
    if best is None or len(person.name) > len(best.name):
        best = person
print(best.name, best is ann, (best and best.boss) is None)
table = {}
for name in ["x", "y"]:
    table[name] = Node(len(table) + 7)
table["x"].next = table["y"]
found = table.get("x")
print(found.next.value, table.get("z") is None, table.get("z"), table.get("y", None).value)
slots = [None] * 3
slots[1] = Node(5)
print(slots[0], slots[1].value, [s is None for s in slots])
maybe = Node(1) if len(slots) > 5 else None
print(maybe, maybe is None, maybe == None, maybe != None)
queue = [root]
order = []
while queue:
    node = queue.pop(0)
    order.append(node.key)
    for child in (node.left, node.right):
        if child:
            queue.append(child)
print(order)

class Graph:
    def __init__(self):
        self.edges = {}

    def connect(self, a, b):
        self.edges.setdefault(a, []).append(b)
        self.edges.setdefault(b, [])

    def reachable(self, start):
        seen, todo = {}, [start]
        while todo:
            at = todo.pop()
            if at not in seen:
                seen[at] = True
                todo.extend(self.edges[at])
        return sorted(seen)

g = Graph()
for a, b in [("a", "b"), ("b", "c"), ("d", "a"), ("c", "b")]:
    g.connect(a, b)
print(g.reachable("a"), g.reachable("d"), g.edges)
