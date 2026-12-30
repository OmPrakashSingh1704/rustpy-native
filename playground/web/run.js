// Runs programs that the compiler has made. The page and the tests share this.

/// Runs a program, given as bytes or compiled. Returns its exit code and the time it
/// ran, in milliseconds. `host` has the functions print(stream,
/// text), readLine() and sleep(milliseconds). With `host.collect`, the output comes in
/// large parts instead of line by line.
export async function run(runtime, { module, data, table }, host) {
  const decoders = [new TextDecoder(), new TextDecoder()];
  const time = performance.timeOrigin + performance.now();
  let exitCode, input = new Uint8Array(0), main;
  const memory = () => page.memory.buffer;
  const env = {
    py_main: () => main(),
    page_print(stream, at, length) {
      host.print(stream, decoders[stream - 1].decode(new Uint8Array(memory(), at, length), { stream: true }));
    },
    page_read(at, length) {
      if (!input.length) input = new TextEncoder().encode(host.readLine());
      const part = input.subarray(0, length);
      new Uint8Array(memory(), at, length).set(part);
      input = input.subarray(part.length);
      return part.length;
    },
    page_exit(code) {
      exitCode = code;
      throw new Error("exit");
    },
    page_sleep: (milliseconds) => host.sleep(milliseconds),
    page_time: () => performance.timeOrigin + performance.now(),
    page_zone: (seconds) => new Date(seconds * 1000).getTimezoneOffset() * -60,
    page_live: () => (host.collect ? 0 : 1),
  };
  const { exports: page } = await WebAssembly.instantiate(runtime, { env });
  const functions = page.__indirect_function_table;
  if (!(module instanceof WebAssembly.Module)) module = await WebAssembly.compile(module);
  const instance = await WebAssembly.instantiate(module, {
    runtime: page,
    page: {
      memory: page.memory,
      table: functions,
      base: page.page_reserve(data + 8),
      table_base: functions.grow(table),
      raised: page.py_raised.value,
    },
  });
  main = instance.exports.main;
  const begin = performance.now();
  const ended = (code) => ({ code, time: performance.now() - begin });
  try {
    return ended(page.page_start());
  } catch (error) {
    if (exitCode !== undefined) return ended(exitCode);
    if (error instanceof RangeError) {
      host.print(2, "RecursionError: the browser has no stack left for the program\n");
      return ended(1);
    }
    throw error;
  }
}
