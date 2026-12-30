// Measures a program with rustpy and with CPython, both as WebAssembly in this
// browser. The page ends this worker to stop a measurement.
import { run } from "./run.js";
import { loadPyodide } from "https://cdn.jsdelivr.net/npm/pyodide@314.0.8/pyodide.mjs";

// Runs a program as a script of its own, and returns what it printed and the time.
const SCRIPT = `
import asyncio, io, sys, time

# Pyodide's own loop belongs to the browser: there, asyncio.run returns before the
# program has ended. This one waits, as in every other Python.
class Loop(asyncio.BaseEventLoop):
    def __init__(self):
        super().__init__()
        self._selector = self

    def select(self, timeout):
        if timeout:
            time.sleep(timeout)
        return []

    def _process_events(self, events):
        pass

    def _write_to_self(self):
        pass

def run_async(main, *, debug=None, loop_factory=None):
    outer = asyncio._get_running_loop()
    asyncio._set_running_loop(None)
    try:
        with asyncio.Runner(debug=debug, loop_factory=Loop) as runner:
            return runner.run(main)
    finally:
        asyncio._set_running_loop(outer)

asyncio.run = run_async

def measure(source, given):
    code = compile(source, "main.py", "exec")
    names = {"__name__": "__main__", "__builtins__": __builtins__}
    printed = io.BytesIO()
    before = sys.stdin, sys.stdout, sys.stderr, sys.getrecursionlimit()
    sys.stdin = io.StringIO(given)
    sys.stdout = io.TextIOWrapper(printed, "utf-8", newline="\\n")
    sys.stderr = io.StringIO()
    begin = time.perf_counter()
    try:
        exec(code, names)
    except BaseException:
        pass  # The page has shown how the program ends.
    sys.stdout.flush()
    took = time.perf_counter() - begin
    output = printed.getvalue().decode("utf-8", "replace")
    sys.stdin, sys.stdout, sys.stderr = before[:3]
    sys.setrecursionlimit(before[3])
    return output, took * 1000

measure
`;

const runtime = WebAssembly.compileStreaming(fetch("runtime.wasm"));
const python = loadPyodide().then((pyodide) => ({
  measure: pyodide.runPython(SCRIPT),
  version: pyodide.runPython("import platform; platform.python_version()"),
}));
let latest = 0;

/// Runs a program again and again for about a second. A browser's clock only counts
/// tenths of milliseconds, but the average of many short runs is more exact.
async function repeat(once) {
  const times = [], begin = performance.now();
  let output;
  while (!times.length || (performance.now() - begin < 1000 && times.length < 400)) {
    let result;
    try {
      result = await once();
    } catch (error) {
      if (times.length) break; // The browser may have no memory for even more runs.
      throw error;
    }
    output = result.output;
    times.push(result.time);
  }
  const average = (list) => list.reduce((sum, time) => sum + time, 0) / list.length;
  times.sort((a, b) => a - b);
  const middle = times[Math.floor(times.length / 2)];
  // Other work of the computer makes some runs slower. Leaving out the slower half
  // would be wrong for short runs, where it depends on when the clock ticks.
  const kept = middle < 2 ? times.filter((time) => time <= middle * 5 + 1) : times.slice(0, Math.ceil(times.length / 2));
  return { output, runs: times.length, time: average(kept) };
}

async function runNative(module, program, input) {
  let output = "";
  const lines = input.match(/[^\n]*\n|[^\n]+$/g) ?? [];
  const { time } = await run(await runtime, { ...program, module }, {
    collect: true, // CPython's output below is collected too.
    print: (stream, text) => { if (stream === 1) output += text; },
    readLine: () => (lines.shift() ?? "").replace(/([^\n])$/, "$1\n"),
    sleep(milliseconds) {
      const end = performance.now() + milliseconds;
      while (performance.now() < end);
    },
  });
  return { output, time };
}

onmessage = async ({ data: { id, source, program, input } }) => {
  latest = id;
  try {
    const { measure, version } = await python;
    if (id !== latest) return; // Another program came while Python was loading.
    postMessage({ id, stage: "native" });
    const module = await WebAssembly.compile(program.module);
    const native = await repeat(() => runNative(module, program, input));
    postMessage({ id, stage: "python", version, native: { time: native.time, runs: native.runs } });
    const interpreted = await repeat(() => {
      const result = measure(source, input);
      const [output, time] = result.toJs();
      result.destroy();
      return { output, time };
    });
    postMessage({
      id, stage: "done", python: { time: interpreted.time, runs: interpreted.runs },
      same: native.output === interpreted.output,
    });
  } catch (error) {
    postMessage({ id, stage: "failed", error: String(error.message ?? error).trim().split("\n").at(-1) });
  }
};
