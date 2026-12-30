"""Compares compiled programs with CPython: python benchmarks/run.py

Prints a Markdown table with the best of several runs of each program. The times
are those of whole processes, so they include starting Python.
"""
import pathlib
import platform
import subprocess
import sys
import tempfile
import time

ROUNDS = 7
here = pathlib.Path(__file__).resolve().parent
programs = sorted(path for path in here.glob("*.py") if path.name != "run.py")


def timed(command):
    start = time.perf_counter()
    result = subprocess.run(command, capture_output=True, check=True)
    return time.perf_counter() - start, result.stdout.split()


subprocess.run(["cargo", "build", "--release"], cwd=here.parent, check=True)
with tempfile.TemporaryDirectory() as folder:
    print(f"CPython {platform.python_version()} on {platform.system()}\n")
    print("| Program | CPython | rustpy | Faster |\n| --- | ---: | ---: | ---: |")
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
        print(f"| `{path.stem}` | {slow * 1000:.0f} ms | {fast * 1000:.0f} ms | {slow / fast:.1f}x |", flush=True)
