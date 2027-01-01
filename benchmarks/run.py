"""Compares compiled programs with CPython, and with PyPy if it is there:

    python benchmarks/run.py [--pypy PROGRAM] [--save SYSTEM]

Prints a Markdown table with the best of several runs of each program. The times
are those of whole processes, so they include starting Python. With --save, the
demo page gets the results; SYSTEM says where they were measured.
"""
import argparse
import json
import pathlib
import platform
import subprocess
import sys
import tempfile
import time

ROUNDS = 7
here = pathlib.Path(__file__).resolve().parent
ABOUT = {
    "methods": "calling a method 3 million times",
    "mandelbrot": "arithmetic with floats",
    "sorting": "a list of a million numbers",
    "fib": "recursive calls",
    "matmul": "nested lists of floats",
    "sieve": "a list of 2 million flags",
    "dict_count": "a dict with numbers as keys",
    "tree": "a binary tree of objects",
    "word_count": "splitting text, a dict of words",
}
# Each time includes this, which matters for programs as short as these.
START = "only starting", "a program that prints 1"
programs = sorted(path for path in here.glob("*.py") if path.name != "run.py")
options = argparse.ArgumentParser()
options.add_argument("--pypy", metavar="PROGRAM")
options.add_argument("--save", metavar="SYSTEM")
options = options.parse_args()


def timed(command):
    start = time.perf_counter()
    result = subprocess.run(command, capture_output=True, check=True)
    return time.perf_counter() - start, result.stdout.split()


def ask(python, code):
    return subprocess.run([python, "-c", code], capture_output=True, check=True, text=True).stdout.strip()


pythons = {"python": sys.executable}
saved = {"python": platform.python_version(), "system": options.save, "rounds": ROUNDS}
names = {"python": f"CPython {platform.python_version()}"}
if options.pypy:
    pythons["pypy"] = options.pypy
    saved["pypy"] = ask(options.pypy, "import sys; print('.'.join(map(str, sys.pypy_version_info[:3])))")
    names["pypy"] = f"PyPy {saved['pypy']}"

subprocess.run(["cargo", "build", "--release"], cwd=here.parent, check=True)
with tempfile.TemporaryDirectory() as folder:
    print(f"On {platform.system()}:\n")
    print(f"| Program | {' | '.join(names.values())} | natrix |\n| --- |{' ---: |' * (len(names) + 1)}")
    results = []
    start = pathlib.Path(folder, "start.py")
    start.write_text("print(1)\n", "utf-8")
    for path in [*programs, start]:
        name, about = START if path == start else (path.stem, ABOUT[path.stem])
        executable = pathlib.Path(folder, path.stem + ".exe")
        build = ["cargo", "run", "--release", "--quiet", "--", "build", str(path), "-o", str(executable)]
        subprocess.run(build, cwd=here.parent, check=True)
        commands = {**{key: [python, str(path)] for key, python in pythons.items()}, "native": [str(executable)]}
        best = {}
        # In turns, so that a slower moment of the computer affects all of them.
        for _ in range(ROUNDS):
            runs = {key: timed(command) for key, command in commands.items()}
            for key, (took, found) in runs.items():
                assert found == runs["python"][1], f"{path.name} prints something else with {key}"
                best[key] = min(took, best.get(key, took))
        times = {key: round(took * 1000) for key, took in best.items()}
        results.append({"name": name, "about": about, **times})
        print(f"| `{name}`: {about} | {' | '.join(f'{took} ms' for took in times.values())} |", flush=True)

if options.save:
    *results, start = results
    results.sort(key=lambda r: r["native"] / r["python"])
    saved["results"] = [*results, start]
    (here / "results.json").write_text(json.dumps(saved, indent=1) + "\n", "utf-8", newline="\n")
