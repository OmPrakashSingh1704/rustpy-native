// What measuring CPython and RustPython has in common. The page and the tests share this.

/// Defines a function that runs a program as a script of its own. It returns what the
/// program printed, the time in milliseconds, and the exception that ended it, if any.
export const MEASURE = `
import io, sys, time

def measure(source, given):
    code = compile(source, "main.py", "exec")
    names = {"__name__": "__main__", "__builtins__": __builtins__}
    printed = io.BytesIO()
    before = sys.stdin, sys.stdout, sys.stderr, sys.getrecursionlimit()
    sys.stdin = io.StringIO(given)
    sys.stdout = io.TextIOWrapper(printed, "utf-8", newline="\\n")
    sys.stderr = io.StringIO()
    error = ""
    begin = time.perf_counter()
    try:
        exec(code, names)
    except SystemExit:
        pass
    except BaseException as e:
        # The page has shown how the program ends.
        error = f"{type(e).__name__}: {e}"
    sys.stdout.flush()
    took = time.perf_counter() - begin
    output = printed.getvalue().decode("utf-8", "replace")
    sys.stdin, sys.stdout, sys.stderr = before[:3]
    sys.setrecursionlimit(before[3])
    return output, took * 1000, error
`;

/// How often and how long, in milliseconds, a program runs again and again. A browser's
/// clock only counts tenths of milliseconds, but the average of many short runs is more exact.
export const RUNS = 400, TIME = 1000;

/// The typical one of several times.
export function typical(times) {
  const average = (list) => list.reduce((sum, time) => sum + time, 0) / list.length;
  times.sort((a, b) => a - b);
  const middle = times[Math.floor(times.length / 2)];
  // Other work of the computer makes some runs slower. Leaving out the slower half
  // would be wrong for short runs, where it depends on when the clock ticks.
  return average(middle < 2 ? times.filter((time) => time <= middle * 5 + 1) : times.slice(0, Math.ceil(times.length / 2)));
}
