// Runs RustPython. The page ends this worker to stop a measurement.
import { measure } from "./rustpython.js";

const module = WebAssembly.compileStreaming(fetch("rustpython.wasm"));

onmessage = async ({ data: { id, source, input } }) => {
  try {
    await module;
    postMessage({ id, stage: "third" });
    postMessage({ id, stage: "third done", third: await measure(await module, source, input) });
  } catch (error) {
    postMessage({ id, stage: "third failed", error: String(error.message ?? error).trim().split("\n").at(-1) });
  }
};
