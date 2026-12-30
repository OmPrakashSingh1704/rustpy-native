import sys
import time
from sys import stdout, stderr
from typing import List, Optional
import typing


class Node:
    def __init__(self, value: int, next: "Optional[Node]" = None):
        self.value = value
        self.next = next


names: List[str] = []
more: typing.List[int] = []
print(names, more, Node(1, Node(2)).next.value)
sys.stdout.write("no line end, ")
stdout.write("then one\n")
print("to a file", file=sys.stdout, end="!\n")
print("flushed", flush=True)
print("several", 1, None, sep=", ", flush=True)
print("none", file=None)
stdout.flush()
print(sys.maxsize, len(sys.argv), sys.byteorder, sys.version_info >= (3, 8, 0))
print(sys.stdin.read(3), sys.stdin.readline(), end="")
print(input("name? "))
for line in sys.stdin:
    if line == "stop\n":
        break
    print("line", line.strip())
print(sys.stdin.readlines(), repr(sys.stdin.read()))
start = time.perf_counter()
time.sleep(0.02)
passed = time.perf_counter() - start
print(0.015 < passed < 5, time.time() > 1.7e9, time.time_ns() > 17 * 10**17, time.monotonic() <= time.monotonic())
try:
    time.sleep(-1)
except ValueError as error:
    print(error)


def finish(code):
    if code == 1:
        return "one"
    sys.exit(code)


print(finish(1))
try:
    finish(3)
except SystemExit as error:
    print("exit", error)
sys.exit()
