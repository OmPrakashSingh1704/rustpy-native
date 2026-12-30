// Compiles programs, so that the page stays responsive.
let compilerModule, runtimeBytes;

async function start() {
  compilerModule ??= WebAssembly.compileStreaming(fetch("rustpy.wasm"));
  runtimeBytes ??= fetch("runtime.wasm").then((response) => response.arrayBuffer());
  const wasm = (await WebAssembly.instantiate(await compilerModule, {})).exports;
  put(wasm, new Uint8Array(await runtimeBytes));
  if (!wasm.use_runtime()) throw new Error("the runtime is damaged");
  return wasm;
}

function put(wasm, bytes) {
  const at = wasm.reserve(bytes.length);
  new Uint8Array(wasm.memory.buffer, at, bytes.length).set(bytes);
}

let compiler = start();
compiler.catch((error) => postMessage({ failed: String(error) }));

onmessage = async ({ data }) => {
  let wasm;
  try {
    wasm = await compiler;
  } catch {
    return; // Already reported.
  }
  const begin = performance.now();
  try {
    put(wasm, new TextEncoder().encode(data.source));
    const length = wasm.compile(data.big);
    const text = new TextDecoder().decode(new Uint8Array(wasm.memory.buffer, wasm.result(), length));
    const result = JSON.parse(text);
    if (result.program) {
      result.program.module = new Uint8Array(wasm.memory.buffer, wasm.program(), result.program.size).slice();
    }
    postMessage({ id: data.id, result, time: performance.now() - begin });
  } catch (error) {
    // The compiler crashed, so its memory cannot be trusted any more.
    compiler = start();
    postMessage({ id: data.id, result: { error: { message: `the compiler crashed: ${error.message}` } }, time: 0 });
  }
};
