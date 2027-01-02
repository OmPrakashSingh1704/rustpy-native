// Runs examples and test programs with the WebAssembly in the given folder, as the
// page does. The examples must print what their executables do, which build.py
// passes as JSON, and the tests what CPython does.
import { readFileSync, readdirSync } from "node:fs";
import { join } from "node:path";
import { run } from "./web/run.js";
import { measure } from "./web/rustpython.js";

const folder = process.argv[2];
const expected = JSON.parse(readFileSync(0, "utf8"));
const examples = JSON.parse(readFileSync(join(folder, "examples.js"), "utf8").replace(/^const EXAMPLES = |;\s*$/g, ""));
const runtimeBytes = readFileSync(join(folder, "runtime.wasm"));
const runtime = await WebAssembly.compile(runtimeBytes);
const { instance } = await WebAssembly.instantiate(readFileSync(join(folder, "natrix.wasm")), {});
const { memory, reserve, use_runtime, compile, result, program } = instance.exports;

function put(bytes) {
  const at = reserve(bytes.length);
  new Uint8Array(memory.buffer, at, bytes.length).set(bytes);
}
put(runtimeBytes);
if (!use_runtime()) throw new Error("the runtime is damaged");

async function outcome(source) {
  put(new TextEncoder().encode(source));
  const length = compile();
  const found = JSON.parse(new TextDecoder().decode(new Uint8Array(memory.buffer, result(), length)));
  if (found.error) return found;
  const module = new Uint8Array(memory.buffer, program(), found.program.size).slice();
  let output = "";
  const host = {
    print: (_, text) => { output += text; },
    readLine: () => "",
    sleep(milliseconds) {
      const end = performance.now() + milliseconds;
      while (performance.now() < end);
    },
  };
  await run(runtime, { ...found.program, module }, host);
  return { ...found, output };
}

let failures = 0;
function check(name, isRight, found) {
  if (isRight) return;
  failures++;
  console.error(`${name}: unexpected result`, found.error ?? found.output);
}

for (const { name, source } of examples) {
  const found = await outcome(source);
  check(name, name === "a type error" ? found.error?.line === 6 : found.output === expected[name], found);
}

// These need files or input, the last digits of the system's math library, or a
// larger stack than in a browser, or random numbers of the system.
const LEFT_OUT = ["arithmetic", "bytes", "combined_files", "csv_dicts", "exception_files", "file_encodings", "file_objects", "files", "folders_and_hashes", "generator_modules", "json_deep", "json_files", "math_module", "pathlib_module", "random_extras", "small_modules", "streams", "system_module"];
const tests = new URL("../tests/programs/", import.meta.url);
const names = readdirSync(tests).filter((name) => name.endsWith(".py")).map((name) => name.slice(0, -3));
const chosen = names.filter((name) => !LEFT_OUT.includes(name));
for (const name of chosen) {
  const text = (ending) => readFileSync(new URL(name + ending, tests), "utf8").replaceAll("\r\n", "\n");
  const found = await outcome(text(".py"));
  check(name, found.output === text(".out"), found);
}

// The page measures RustPython too.
const rustpython = await WebAssembly.compile(readFileSync(join(folder, "rustpython.wasm")));
const { output, error, runs, time } = await measure(rustpython, "import time\nprint(input() + 'é')\ntime.sleep(0.01)\n[][1]\n", "typed\n");
check("RustPython", output === "typedé\n" && error.startsWith("IndexError") && runs > 1 && time >= 10, { output, error });
if (failures) process.exit(1);
console.log(`${examples.length} examples and ${chosen.length} tests work as WebAssembly`);
