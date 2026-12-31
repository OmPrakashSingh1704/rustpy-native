// Measures a program with natrix and with CPython, both as WebAssembly in this
// browser. The page ends this worker to stop a measurement.
import { MEASURE, RUNS, TIME, typical } from "./measure.js";
import { run } from "./run.js";
import { loadPyodide } from "https://cdn.jsdelivr.net/npm/pyodide@314.0.8/pyodide.mjs";

const SCRIPT = `${MEASURE}
import asyncio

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

measure
`;

const runtime = WebAssembly.compileStreaming(fetch("runtime.wasm"));
const python = loadPyodide().then((pyodide) => ({
  measure: pyodide.runPython(SCRIPT),
  version: pyodide.runPython("import platform; platform.python_version()"),
}));
let latest = 0;

/// Runs a program again and again for about a second.
async function repeat(once) {
  const times = [], begin = performance.now();
  let last;
  while (!times.length || (performance.now() - begin < TIME && times.length < RUNS)) {
    try {
      last = await once();
    } catch (error) {
      if (times.length) break; // The browser may have no memory for even more runs.
      throw error;
    }
    times.push(last.time);
  }
  return { ...last, runs: times.length, time: typical(times) };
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
    postMessage({ id, stage: "python", version, native });
    const interpreted = await repeat(() => {
      const result = measure(source, input);
      const [output, time, error] = result.toJs();
      result.destroy();
      return { output, time, error };
    });
    postMessage({
      id, stage: "done", python: interpreted, same: native.output === interpreted.output,
    });
  } catch (error) {
    postMessage({ id, stage: "failed", error: String(error.message ?? error).trim().split("\n").at(-1) });
  }
};
