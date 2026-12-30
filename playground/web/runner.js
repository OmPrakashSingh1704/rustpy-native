// Runs programs, one at a time. The page ends this worker to stop one.
import { run } from "./run.js";

const runtime = WebAssembly.compileStreaming(fetch("runtime.wasm"));
let waiting = [], last = 0;

function send() {
  if (waiting.length) postMessage({ output: waiting });
  waiting = [];
  last = performance.now();
}

function print(stream, text) {
  const latest = waiting.at(-1);
  if (latest?.stream === stream) latest.text += text;
  else waiting.push({ stream, text });
  if (performance.now() - last > 40) send();
}

onmessage = async ({ data: { program, input } }) => {
  const lines = input ? input.match(/[^\n]*\n|[^\n]+$/g) : [];
  const host = {
    print,
    readLine() {
      let line = lines.shift() ?? "";
      if (line && !line.endsWith("\n")) line += "\n";
      print(3, line);
      return line;
    },
    sleep(milliseconds) {
      send();
      const end = performance.now() + milliseconds;
      while (performance.now() < end); // A worker cannot wait in another way.
    },
  };
  let code, crash;
  const module = await runtime;
  const begin = performance.now();
  try {
    code = await run(module, program, host);
  } catch (error) {
    crash = String(error);
  }
  const time = performance.now() - begin;
  send();
  postMessage({ done: true, code, crash, time });
};
