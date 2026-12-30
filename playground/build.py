"""Builds the demo page: python playground/build.py [FOLDER]

Needs the target wasm32-unknown-unknown and Node.js, which checks that the compiler
works as WebAssembly. Writes the page to `site`, or to FOLDER.
"""
import json
import os
import pathlib
import shutil
import subprocess
import sys

here = pathlib.Path(__file__).resolve().parent
root = here.parent
site = pathlib.Path(sys.argv[1] if len(sys.argv) > 1 else root / "site").resolve()
target = pathlib.Path(os.environ.get("CARGO_TARGET_DIR", root / "target"))
ORDER = ["sum", "shapes", "primes", "decorators", "words", "tasks", "big_numbers", "mandelbrot"]


def run(*command, **options):
    return subprocess.run(command, cwd=root, check=True, **options)


run("cargo", "build", "--release")
run("cargo", "build", "--release", "-p", "rustpy-playground", "--target", "wasm32-unknown-unknown")

examples = []
for name in ORDER:
    path = root / "examples" / f"{name}.py"
    result = run("cargo", "run", "--release", "--quiet", "--", "run", str(path), capture_output=True)
    output = result.stdout.decode("utf-8").replace("\r\n", "\n")
    examples.append({"name": name.replace("_", " "), "source": path.read_text("utf-8"), "output": output})
wrong = 'total = 0\nfor n in [1, 2, 3]:\n    total += n\n\n# A variable keeps one type. This is found before the program runs:\ntotal = "six"\nprint(total)\n'
examples.append({"name": "a type error", "source": wrong, "output": ""})

shutil.copytree(here / "web", site, dirs_exist_ok=True)
shutil.copy(target / "wasm32-unknown-unknown" / "release" / "rustpy_playground.wasm", site / "rustpy.wasm")
(site / "examples.js").write_text(f"const EXAMPLES = {json.dumps(examples, indent=1)};\n", "utf-8", newline="\n")
speed = json.loads((root / "benchmarks" / "results.json").read_text("utf-8"))
(site / "speed.js").write_text(f"const SPEED = {json.dumps(speed, indent=1)};\n", "utf-8", newline="\n")
run("node", str(here / "check.mjs"), str(site))
print(f"The page is in {site}")
