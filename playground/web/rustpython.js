// Measures a program with RustPython. The page and the tests share this.
import { MEASURE, RUNS, TIME, typical } from "./measure.js";

const SCRIPT = `${MEASURE}
import json
source, given = sys.argv[1:]
sys.argv[:] = ["main.py"]
times, begin = [], time.perf_counter()
while not times or (len(times) < ${RUNS} and time.perf_counter() - begin < ${TIME / 1000}):
    output, took, error = measure(source, given)
    times.append(took)
print(json.dumps({"output": output, "times": times, "error": error}))
`;

class Exit extends Error {}

/// The few functions of an operating system that RustPython needs, as defined by WASI
/// (preview 1). There are no files.
function system(args, memory, print) {
  const [OK, BAD_FILE, NOT_SUPPORTED] = [0, 8, 52];
  const view = () => new DataView(memory());
  const bytes = (at, length) => new Uint8Array(memory(), at, length);
  const texts = args.map((text) => new TextEncoder().encode(`${text}\0`));
  const now = (clock) => BigInt(Math.round((clock === 0 ? Date.now() : performance.now()) * 1e6));
  const sizes = (list) => (count, size) => {
    view().setUint32(count, list.length, true);
    view().setUint32(size, list.reduce((sum, text) => sum + text.length, 0), true);
    return OK;
  };
  const functions = {
    args_sizes_get: sizes(texts),
    args_get(list, at) {
      for (const text of texts) {
        view().setUint32(list, at, true);
        bytes(at, text.length).set(text);
        list += 4;
        at += text.length;
      }
      return OK;
    },
    environ_sizes_get: sizes([]),
    environ_get: () => OK,
    random_get(at, length) {
      for (let done = 0; done < length; done += 65536) {
        crypto.getRandomValues(bytes(at + done, Math.min(65536, length - done)));
      }
      return OK;
    },
    clock_res_get(_, at) {
      view().setBigUint64(at, 1000n, true);
      return OK;
    },
    clock_time_get(clock, _, at) {
      view().setBigUint64(at, now(clock), true);
      return OK;
    },
    fd_fdstat_get(file, at) {
      if (file > 2) return BAD_FILE;
      bytes(at, 24).fill(0);
      view().setUint8(at, 2); // a device
      view().setBigUint64(at + 8, 0xffffffffn, true);
      return OK;
    },
    fd_filestat_get(file, at) {
      if (file > 2) return BAD_FILE;
      bytes(at, 64).fill(0);
      view().setUint8(at + 16, 2);
      return OK;
    },
    fd_prestat_get: () => BAD_FILE,
    fd_read(_file, _parts, _count, length) {
      view().setUint32(length, 0, true);
      return OK;
    },
    fd_write(file, parts, count, length) {
      let all = 0;
      for (let i = 0; i < count; i++) {
        const [at, size] = [view().getUint32(parts + 8 * i, true), view().getUint32(parts + 8 * i + 4, true)];
        print(file, bytes(at, size));
        all += size;
      }
      view().setUint32(length, all, true);
      return OK;
    },
    // Only `time.sleep` waits for something.
    poll_oneoff(waits, events, _count, happened) {
      if (view().getUint8(waits + 8) !== 0) return NOT_SUPPORTED;
      const [clock, time] = [view().getUint32(waits + 16, true), view().getBigUint64(waits + 24, true)];
      const end = view().getUint16(waits + 40, true) & 1 ? time : now(clock) + time;
      while (now(clock) < end);
      const which = view().getBigUint64(waits, true);
      bytes(events, 32).fill(0);
      view().setBigUint64(events, which, true);
      view().setUint32(happened, 1, true);
      return OK;
    },
    proc_exit(code) { throw new Exit(String(code)); },
    sched_yield: () => OK,
  };
  return new Proxy(functions, { get: (all, name) => all[name] ?? (() => NOT_SUPPORTED) });
}

/// Runs the program for about a second. Returns the same as the other measurements.
export async function measure(module, source, input) {
  let instance;
  const decoders = [new TextDecoder(), new TextDecoder()], texts = ["", ""];
  const print = (file, part) => { texts[file - 1] += decoders[file - 1].decode(part, { stream: true }); };
  const functions = system(["rustpython", "-c", SCRIPT, source, input], () => instance.exports.memory.buffer, print);
  const names = WebAssembly.Module.imports(module).map(({ name }) => [name, functions[name]]);
  instance = await WebAssembly.instantiate(module, { wasi_snapshot_preview1: Object.fromEntries(names) });
  try {
    instance.exports._start();
  } catch (error) {
    if (!(error instanceof Exit)) throw error;
  }
  if (!texts[0]) throw new Error(texts[1].trim().split("\n").at(-1) || "it printed nothing");
  const { output, times, error } = JSON.parse(texts[0]);
  return { output, error, runs: times.length, time: typical(times) };
}
