# sys
import sys
from sys import version_info as v, float_info
print(v >= (3, 8), v[:2], v.major, v[0] == 3, sys.version_info < (4,), sys.hexversion >> 16, sys.api_version, sys.version[:4], v[3:])
print(float_info, sys.float_info.epsilon, sys.float_info.max, sys.maxunicode, sys.getdefaultencoding(), sys.intern("a") == "a", sys.byteorder, sys.maxsize, sys.float_repr_style)
if sys.version_info < (3, 11): print("old")
print("%d.%d" % sys.version_info[:2], "{0.major}.{0.minor}".format(sys.version_info), len(v), repr(v)[:40])

# traceback
import traceback
print(1)

# logging
import logging
print(1)

# decimal
import decimal
print(1)

# uuid
import uuid
print(1)

# secrets
import secrets
print(1)

# warnings
import warnings
print(1)

# pprint
import pprint
print(1)

# queue
import queue
print(1)

# subprocess
import subprocess
print(1)

# difflib
import difflib
print(1)

# os
import os
print(1)

# random
import random
print(1)

# struct
import struct
print(1)

# argparse
import argparse
print(1)

# time
import time
print(1)
