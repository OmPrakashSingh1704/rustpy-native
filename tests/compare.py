"""Compares test programs and examples with the CPython that runs this script:

    python tests/compare.py [NAME...]

The `.out` files were written on one system. This finds out whether the compiler does
the same as CPython on yours, for example where the math library differs.
"""
import concurrent.futures
import os
import pathlib
import subprocess
import sys
import tempfile

root = pathlib.Path(__file__).resolve().parent.parent
paths = [root / "tests" / "programs" / f"{name}.py" for name in ("math_module", "files", "complex_numbers", "random_module", "fstrings")]
paths += sorted((root / "examples").glob("*.py"))
if sys.argv[1:]:
    paths = [path for path in paths if path.stem in sys.argv[1:]]
subprocess.run(["cargo", "build", "--release"], cwd=root, check=True)
target = pathlib.Path(os.environ.get("CARGO_TARGET_DIR", root / "target"))
compiler = target / "release" / ("natrix.exe" if os.name == "nt" else "natrix")


def output(*command):
    environment = {**os.environ, "PYTHONUTF8": "1", "PYTHONWARNINGS": "ignore"}
    with tempfile.TemporaryDirectory() as folder:
        result = subprocess.run(command, cwd=folder, env=environment, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    return result.stdout.decode("utf-8", "replace").replace("\r\n", "\n").split("\n")


def differences(path):
    expected, found = output(sys.executable, str(path)), output(str(compiler), "run", str(path))
    lines = [f"  line {i}\n    CPython: {a}\n    natrix:  {b}" for i, (a, b) in enumerate(zip(expected, found), 1) if a != b]
    if len(expected) != len(found):
        lines.append(f"  CPython prints {len(expected)} lines, natrix {len(found)}")
    return lines


output(str(compiler), "run", str(root / "examples" / "sum.py"))  # Compiles the runtime.
with concurrent.futures.ThreadPoolExecutor(4) as pool:
    results = list(pool.map(differences, paths))
for path, lines in zip(paths, results):
    print(f"{path.stem}: {'different' if lines else 'ok'}", *lines, sep="\n")
sys.exit(any(results))
