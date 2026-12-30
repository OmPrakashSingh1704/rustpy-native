# Errors of the system. Only the value of a SystemExit is read here, so the
# arguments of other exceptions keep the types that they have.
import os
import sys

for action in [lambda: os.remove("nope.txt"), lambda: os.rename("nope1", "nope2"), lambda: os.rmdir("nope")]:
    try:
        action()
    except FileNotFoundError as e:
        # The rest of the text depends on the system.
        print(repr(e).split(",")[0], str(e).split("] ")[0][-2:], str(e).split(": ")[1])
try:
    open("missing file.txt")
except OSError as e:
    print(type(e).__name__, str(e).split(": ")[1])
for i in range(3):
    try:
        if i == 0:
            sys.exit(None)
        sys.exit(i)
    except SystemExit as e:
        print(repr(e), e.code)
