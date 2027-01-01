"""Builds the demo page: python playground/build.py [FOLDER]

Needs the target wasm32-unknown-unknown, the component rust-src, and Node.js, which
runs the examples and tests as the page does. Writes the page to `site`, or to FOLDER.
"""
import hashlib
import json
import os
import pathlib
import re
import shutil
import subprocess
import sys
import urllib.request

here = pathlib.Path(__file__).resolve().parent
root = here.parent
site = pathlib.Path(sys.argv[1] if len(sys.argv) > 1 else root / "site").resolve()
target = pathlib.Path(os.environ.get("CARGO_TARGET_DIR", root / "target"))
ORDER = ["sum", "shapes", "primes", "decorators", "words", "tasks", "big_numbers", "mandelbrot"]
SPEED = ["fib", "methods", "sorting", "matmul", "sieve", "dict_count", "tree", "word_count"]
# RustPython takes part in the comparison. GitHub does not let pages load its releases, so
# the page has a copy.
RUSTPYTHON = "https://github.com/RustPython/RustPython/releases/download/2026-12-28-main-114/rustpython-release-wasm32-wasip1.wasm"
RUSTPYTHON_HASH = "a12441c69006d13bfbb4e1eb2be3bdbf502c33fa7be9cc665cf89ef470f9ef8b"


def rustpython():
    path = target / f"rustpython-{RUSTPYTHON_HASH[:12]}.wasm"
    if not path.exists():
        with urllib.request.urlopen(RUSTPYTHON, timeout=120) as answer:
            data = answer.read()
        if hashlib.sha256(data).hexdigest() != RUSTPYTHON_HASH:
            sys.exit("the download of RustPython is not the expected file")
        path.write_bytes(data)
    return path


def run(*command, **options):
    return subprocess.run(command, cwd=root, check=True, **options)


run("cargo", "build", "--release")
run("cargo", "build", "--release", "-p", "natrix-playground", "--target", "wasm32-unknown-unknown")
# The runtime passes on errors by unwinding, for which WebAssembly needs a standard
# library that was compiled for it. That is an unstable feature of cargo. The older kind
# of exceptions also works in browsers from before 2025.
unwinding = {**os.environ, "RUSTC_BOOTSTRAP": "1", "RUSTFLAGS": "-Cpanic=unwind -Cllvm-args=-wasm-use-legacy-eh=true"}
run("cargo", "build", "--release", "-Zbuild-std=std,panic_unwind", "-p", "natrix-playground-runtime",
    "--target", "wasm32-unknown-unknown", env=unwinding)

examples, expected = [], {}
for path in [root / "examples" / f"{name}.py" for name in ORDER] + [root / "benchmarks" / f"{name}.py" for name in SPEED]:
    name = path.stem
    result = run("cargo", "run", "--release", "--quiet", "--", "run", str(path), capture_output=True)
    expected[name.replace("_", " ")] = result.stdout.decode("utf-8").replace("\r\n", "\n")
    examples.append({"name": name.replace("_", " "), "source": path.read_text("utf-8")})
wrong = 'total = 0\nfor n in [1, 2, 3]:\n    total += n\n\n# This is found before the program runs:\nprint(total + "six")\n'
examples.append({"name": "a type error", "source": wrong})


def native_times():
    """The rows of the table with the results of benchmarks/run.py."""
    found = json.loads((root / "benchmarks" / "results.json").read_text("utf-8"))
    rows = []
    for result in found["results"]:
        times = [result[key] for key in ("native", "pypy", "python")]
        cells = "".join(f"<td>{f'<b>{took} ms</b>' if took == min(times) else f'{took} ms'}</td>" for took in times)
        rows.append(f"<tr><th scope=\"row\">{result['name'].replace('_', ' ')} <span>{result['about']}</span></th>{cells}</tr>")
    return {"ROWS": "\n".join(rows), **{key.upper(): str(found[key]) for key in ("python", "pypy", "rounds", "system")}}


shutil.copytree(here / "web", site, dirs_exist_ok=True)
built = target / "wasm32-unknown-unknown" / "release"
shutil.copy(built / "natrix_playground.wasm", site / "natrix.wasm")
shutil.copy(built / "natrix_playground_runtime.wasm", site / "runtime.wasm")
shutil.copy(rustpython(), site / "rustpython.wasm")
(site / "examples.js").write_text(f"const EXAMPLES = {json.dumps(examples, indent=1)};\n", "utf-8", newline="\n")
# Browsers keep files for some minutes. New addresses for changed files make sure that
# they never mix old and new ones.
names = ["examples.js", "style.css", "natrix.wasm", "runtime.wasm", "rustpython.wasm", "run.js", "runner.js",
         "measure.js", "compare.js", "rustpython.js", "third.js", "worker.js", "page.js"]
version = hashlib.sha256(b"".join((site / name).read_bytes() for name in names)).hexdigest()[:12]
for path in [*site.glob("*.js"), site / "index.html"]:
    if path.name != "examples.js":
        text = re.sub(rf'"((?:\./)?(?:{"|".join(map(re.escape, names))}))"', rf'"\1?v={version}"', path.read_text("utf-8"))
        path.write_text(text, "utf-8", newline="\n")
page = (site / "index.html").read_text("utf-8")
for key, value in native_times().items():
    page = page.replace(f"{{{{{key}}}}}", value)
(site / "index.html").write_text(page, "utf-8", newline="\n")
run("node", str(here / "check.mjs"), str(site), input=json.dumps(expected).encode())
print(f"The page is in {site}")
