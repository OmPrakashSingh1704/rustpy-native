class Node:
    def __init__(self, key):
        self.key = key
        self.left = None
        self.right = None
def insert(root, key):
    node = root
    while True:
        if key < node.key:
            if node.left is None:
                node.left = Node(key)
                return
            node = node.left
        else:
            if node.right is None:
                node.right = Node(key)
                return
            node = node.right
def total(n):
    if n is None:
        return 0
    return n.key % 3 + total(n.left) + total(n.right)
root = Node(500000)
x = 12345
for i in range(100000):
    x = (x * 1103515 + 12345) % 1000003
    insert(root, x)
print(total(root))
