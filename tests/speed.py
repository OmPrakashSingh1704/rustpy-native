"""Checks that compiled programs are faster than CPython and RustPython:

    python tests/speed.py

CPython is the one that runs this script; RustPython is downloaded. All three run
`tests/speed/features.py`, which has a function for each feature, and the programs in
`benchmarks`. This fails if natrix is not the fastest in one of them, or if the results
differ. Close the programs that keep your computer busy, as they make all times longer.
"""
import concurrent.futures
import hashlib
import os
import pathlib
import platform
import shutil
import subprocess
import sys
import tempfile
import time
import urllib.request
import zipfile

root = pathlib.Path(__file__).resolve().parent.parent
target = pathlib.Path(os.environ.get("CARGO_TARGET_DIR", root / "target")).resolve()
FEATURES = root / "tests" / "speed" / "features.py"
PROGRAMS = sorted(path for path in (root / "benchmarks").glob("*.py") if path.name != "run.py")
# Everything is measured this often. What is not faster then is measured again, because
# other work of the computer can make a run slower, but nothing makes one faster.
ROUNDS, MOST_ROUNDS = 3, 12
# RustPython has a fast library for big integers, and neither is clearly ahead. Here,
# natrix may take a little longer, by this factor.
ABOUT_EQUAL = {("big_integer_powers", "RustPython"): 1.5, ("big_integer_to_text", "RustPython"): 1.5}

# The version that the demo page has, too.
RELEASE = "https://github.com/RustPython/RustPython/releases/download/2026-12-28-main-114/"
LIBRARY = "rustpython-lib.zip", "993b07dc94ed0446b904478f01d94fd2d0ae3f1413c63e88af431e4eda0f616a"
RUSTPYTHON = {
    ("Linux", "x86_64"): ("rustpython-release-Linux-x86_64-unknown-linux-gnu", "c30687fbc581db077f1d415445d73093eda196c1ff3403996fa600be280cafed"),
    ("Darwin", "arm64"): ("rustpython-release-macOS-aarch64-apple-darwin", "40fdc266ca43175e88c7eb700ca671a3f1cc876d9596a2a1412914f0a2334c9e"),
    ("Windows", "AMD64"): ("rustpython-release-Windows-x86_64-pc-windows-msvc.exe", "00f02c10888abe9e04a39f81901dda66971f02ba144ceafedb398414fdb7b674"),
}


def download(name, expected, folder):
    path = folder / name
    if not path.exists():
        with urllib.request.urlopen(RELEASE + name, timeout=300) as answer:
            data = answer.read()
        if hashlib.sha256(data).hexdigest() != expected:
            sys.exit(f"the download of {name} is not the expected file")
        path.write_bytes(data)
    return path


def rustpython():
    """The path of RustPython and that of its library."""
    system = platform.system(), platform.machine()
    if system not in RUSTPYTHON:
        sys.exit(f"RustPython has no download for {' '.join(system)}")
    folder = target / "rustpython" / LIBRARY[1][:12]
    folder.mkdir(parents=True, exist_ok=True)
    program = download(*RUSTPYTHON[system], folder)
    program.chmod(0o755)
    if not (folder / "Lib").exists():
        unpacked = folder / "unpacked"
        shutil.rmtree(unpacked, ignore_errors=True)
        with zipfile.ZipFile(download(*LIBRARY, folder)) as archive:
            archive.extractall(unpacked)
        (unpacked / "Lib").rename(folder / "Lib")
    return program, folder / "Lib"


def run(command, folder, environment):
    begin = time.perf_counter()
    result = subprocess.run([str(part) for part in command], cwd=folder, env=environment, capture_output=True, timeout=600)
    took = (time.perf_counter() - begin) * 1000
    if result.returncode:
        sys.exit(f"{command[0]} failed with {command[-1]}:\n{result.stderr.decode('utf-8', 'replace')[-2000:]}")
    return result.stdout.decode("utf-8").replace("\r\n", "\n"), took


def main():
    subprocess.run(["cargo", "build", "--release", "--locked"], cwd=root, check=True)
    compiler = target / "release" / ("natrix.exe" if os.name == "nt" else "natrix")
    interpreter, library = rustpython()
    plain = {**os.environ, "PYTHONUTF8": "1"}
    with tempfile.TemporaryDirectory() as folder:
        def build(path):
            executable = pathlib.Path(folder, path.stem + ".exe")
            subprocess.run([compiler, "build", path, "-o", executable], check=True)
            return executable

        paths = [FEATURES, *PROGRAMS]
        first = build(paths[0])  # Compiles the runtime, which the others use too.
        with concurrent.futures.ThreadPoolExecutor(4) as pool:
            executables = dict(zip(paths, [first, *pool.map(build, paths[1:])]))
        python = f"CPython {platform.python_version()}"
        commands = {
            "natrix": (lambda path: [executables[path]], plain),
            "CPython": (lambda path: [sys.executable, path], plain),
            "RustPython": (lambda path: [interpreter, path], {**plain, "RUSTPYTHONPATH": str(library)}),
        }
        best, results = {}, {}

        def measure(path, name):
            command, environment = commands[name]
            output, took = run(command(path), folder, environment)
            found = [(path.stem, output, took)]
            if path == FEATURES:
                found = [(line[0], line[1], float(line[2])) for line in map(str.split, output.splitlines())]
            for feature, result, took in found:
                best[feature, name] = min(took, best.get((feature, name), took))
                results[feature, name] = result
            return [feature for feature, _, _ in found]

        def is_faster(feature, other):
            return best[feature, "natrix"] < best[feature, other] * ABOUT_EQUAL.get((feature, other), 1)

        print(f"\n{'Milliseconds':26}{'natrix':>10}{python:>16}{'RustPython':>12}")
        problems = []
        for path in paths:
            features = measure(path, "natrix")
            for name in ("CPython", "RustPython"):
                if measure(path, name) != features:
                    sys.exit(f"{path.name} does not measure the same with {name}")
            for round in range(1, MOST_ROUNDS):
                slower = {name for name in ("CPython", "RustPython") for feature in features if not is_faster(feature, name)}
                if round >= ROUNDS and not slower:
                    break
                measure(path, "natrix")
                if round < ROUNDS:
                    measure(path, "CPython")
                # The others get another chance too, where it matters.
                for name in slower - ({"CPython"} if round < ROUNDS else set()):
                    measure(path, name)
            for feature in features:
                times = [best[feature, name] for name in commands]
                print(f"{feature:26}{times[0]:10.3f}{times[1]:16.3f}{times[2]:12.3f}", flush=True)
                for name in ("CPython", "RustPython"):
                    if results[feature, name] != results[feature, "natrix"]:
                        problems.append(f"{feature}: {name} has another result")
                    if not is_faster(feature, name):
                        problems.append(f"{feature}: {best[feature, 'natrix'] / best[feature, name]:.2f} times as long as {name}")
    if problems:
        sys.exit("\nnatrix is not the fastest, or wrong:\n  " + "\n  ".join(problems))
    measured = len({feature for feature, _ in best})
    print(f"\nnatrix is faster than {python} in all {measured}, and than RustPython in {measured - len(ABOUT_EQUAL)}")
    print("About equal to RustPython: " + ", ".join(feature for feature, _ in ABOUT_EQUAL))


main()
