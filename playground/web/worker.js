// Runs the compiler, so that the page stays responsive.
let program;

async function start() {
  program ??= WebAssembly.compileStreaming(fetch("rustpy.wasm"));
  return (await WebAssembly.instantiate(await program, {})).exports;
}

let compiler = start();
compiler.then(() => postMessage({ ready: true }), (error) => postMessage({ failed: String(error) }));

onmessage = async ({ data }) => {
  let wasm;
  try {
    wasm = await compiler;
  } catch {
    return; // Already reported.
  }
  const begin = performance.now();
  try {
    const source = new TextEncoder().encode(data.source);
    const at = wasm.reserve(source.length);
    new Uint8Array(wasm.memory.buffer, at, source.length).set(source);
    const length = wasm.compile(data.big);
    const text = new TextDecoder().decode(new Uint8Array(wasm.memory.buffer, wasm.result(), length));
    postMessage({ id: data.id, result: JSON.parse(text), time: performance.now() - begin });
  } catch (error) {
    // The compiler crashed, so its memory cannot be trusted any more.
    compiler = start();
    postMessage({ id: data.id, result: { error: { message: `the compiler crashed: ${error.message}` } }, time: 0 });
  }
};
