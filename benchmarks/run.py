"""Compares compiled programs with CPython: python benchmarks/run.py [--save SYSTEM]

Prints a Markdown table with the best of several runs of each program. The times
are those of whole processes, so they include starting Python. With --save, the
demo page gets the results; SYSTEM says where they were measured.
"""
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
programs = sorted(path for path in here.glob("*.py") if path.name != "run.py")


def timed(command):
    start = time.perf_counter()
    result = subprocess.run(command, capture_output=True, check=True)
    return time.perf_counter() - start, result.stdout.split()


subprocess.run(["cargo", "build", "--release"], cwd=here.parent, check=True)
with tempfile.TemporaryDirectory() as folder:
    print(f"CPython {platform.python_version()} on {platform.system()}\n")
    print("| Program | CPython | natrix | Faster |\n| --- | ---: | ---: | ---: |")
    results = []
    for path in programs:
        executable = pathlib.Path(folder, path.stem + ".exe")
        build = ["cargo", "run", "--release", "--quiet", "--", "build", str(path), "-o", str(executable)]
        subprocess.run(build, cwd=here.parent, check=True)
        python, native = [], []
        for _ in range(ROUNDS):
            slow, expected = timed([sys.executable, str(path)])
            fast, found = timed([str(executable)])
            assert found == expected, f"{path.name} prints something else"
            python.append(slow)
            native.append(fast)
        slow, fast = min(python), min(native)
        results.append({"name": path.stem, "about": ABOUT[path.stem], "python": round(slow * 1000), "native": round(fast * 1000)})
        print(f"| `{path.stem}`: {ABOUT[path.stem]} | {slow * 1000:.0f} ms | {fast * 1000:.0f} ms | {slow / fast:.1f}x |", flush=True)

if sys.argv[1:2] == ["--save"]:
    results.sort(key=lambda r: r["native"] / r["python"])
    saved = {"python": platform.python_version(), "system": sys.argv[2], "rounds": ROUNDS, "results": results}
    (here / "results.json").write_text(json.dumps(saved, indent=1) + "\n", "utf-8", newline="\n")
