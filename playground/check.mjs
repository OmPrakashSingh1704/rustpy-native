// Compiles every example with the WebAssembly in the given folder.
import { readFileSync } from "node:fs";
import { join } from "node:path";

const folder = process.argv[2];
const examples = JSON.parse(readFileSync(join(folder, "examples.js"), "utf8").replace(/^const EXAMPLES = |;\s*$/g, ""));
const { instance } = await WebAssembly.instantiate(readFileSync(join(folder, "rustpy.wasm")), {});
const { memory, reserve, compile, result } = instance.exports;

for (const { name, source } of examples) {
  const bytes = new TextEncoder().encode(source);
  const at = reserve(bytes.length);
  new Uint8Array(memory.buffer, at, bytes.length).set(bytes);
  const length = compile(false);
  const found = JSON.parse(new TextDecoder().decode(new Uint8Array(memory.buffer, result(), length)));
  const expected = name === "a type error" ? found.error?.line === 6 : !found.error && found.asm.includes("<module>");
  if (!expected) {
    console.error(`${name}: unexpected result`, found.error);
    process.exit(1);
  }
}
console.log(`${examples.length} examples compile as WebAssembly`);
