"use strict";
const $ = (id) => document.getElementById(id);
const source = $("source"), gutter = $("gutter"), view = $("view"), status = $("status");

const STAGES = [
  ["tokens", "Tokens", "The lexer splits the text into words, numbers and symbols."],
  ["ast", "Syntax tree", "The parser finds the structure."],
  ["ir", "IR", "Types are known now. Each function appears once for every combination of argument types it is called with, and calls that count references have been added."],
  ["clif", "Cranelift IR", "The input of the code generator: basic blocks with typed values."],
  ["asm", "Machine code", "What an executable for Linux on x86-64 contains, before linking. Names starting with py_ are functions of the runtime. This page runs the same program as WebAssembly instead."],
];
let stage = "ir", result = {}, latest = 0, timer;
const tabs = $("stages");
STAGES.forEach(([key, name], i) => {
  if (i) tabs.insertAdjacentHTML("beforeend", '<span class="arrow" aria-hidden="true">→</span>');
  const tab = document.createElement("button");
  tab.type = "button";
  tab.id = `tab-${key}`;
  tab.textContent = name;
  tab.setAttribute("role", "tab");
  tab.setAttribute("aria-controls", "view");
  tab.onclick = () => { stage = key; show(); };
  tabs.append(tab);
});
tabs.onkeydown = (event) => {
  const step = { ArrowRight: 1, ArrowLeft: -1 }[event.key];
  if (!step) return;
  const open = [...tabs.querySelectorAll("button:not(:disabled)")];
  const next = open[(open.indexOf(document.activeElement) + step + open.length) % open.length];
  next.click();
  next.focus();
};

const example = () => EXAMPLES.find((e) => e.source === source.value);

function show() {
  const { error } = result;
  let reached = true;
  for (const [key] of STAGES) {
    const tab = $(`tab-${key}`);
    const present = key in result;
    // The first stage without a result is the one that failed.
    tab.classList.toggle("failed", Boolean(error) && !present && reached);
    tab.disabled = !present && !(error && reached);
    reached &&= present;
  }
  if (error && !(stage in result)) stage = STAGES.find(([key]) => !(key in result))[0];
  for (const [key] of STAGES) {
    const tab = $(`tab-${key}`);
    tab.setAttribute("aria-selected", key === stage);
    tab.tabIndex = key === stage ? 0 : -1;
  }
  const failed = Boolean(error) && !(stage in result);
  view.classList.toggle("error", failed);
  if (failed) {
    view.textContent = describe(error);
    $("about").textContent = "The program was rejected here.";
  } else {
    view.textContent = result[stage] ?? "";
    $("about").textContent = STAGES.find(([key]) => key === stage)[2];
  }
  view.scrollTop = 0;
}

function describe({ line, col, message }) {
  if (!line) return message;
  const text = source.value.split("\n")[line - 1] ?? "";
  const pad = [...text].slice(0, col - 1).map((c) => (c === "\t" ? "\t" : " ")).join("");
  return `main.py:${line}:${col}: error: ${message}\n    ${text}\n    ${pad}^`;
}

function number() {
  const count = source.value.split("\n").length;
  const bad = result.error?.line;
  gutter.innerHTML = Array.from({ length: count }, (_, i) => `<span${i + 1 === bad ? ' class="bad"' : ""}>${i + 1}</span>`).join("");
  gutter.scrollTop = source.scrollTop;
}

const worker = new Worker("worker.js");
function compileNow() {
  clearTimeout(timer);
  timer = undefined;
  compile();
}
function compile() {
  worker.postMessage({ id: ++latest, source: source.value, big: $("big").checked });
}
worker.onmessage = ({ data }) => {
  if (data.failed) {
    status.className = "error";
    status.textContent = `The compiler could not be loaded: ${data.failed}`;
    return;
  }
  if (data.id !== latest) return;
  compiled = data.id;
  result = data.result;
  const { error, warnings = [] } = result;
  status.className = error ? "error" : "";
  status.textContent = error
    ? `${error.line ? `Line ${error.line}: ` : ""}${error.message}`
    : `Compiled in ${Math.max(1, Math.round(data.time))} ms.${warnings.map((w) => ` Warning: ${w}.`).join("")}`;
  number();
  show();
  if (runNext) run();
};

// ---- Running ----

const output = $("output"), button = $("run"), ran = $("ran");
const MOST = 500_000;
// Whether to run as soon as the program is compiled, and what is there to run.
let runNext = false, compiled = null, runner, running = false, printed = 0;

function newRunner() {
  runner = new Worker("runner.js", { type: "module" });
  runner.onmessage = ({ data }) => {
    if (data.output) data.output.forEach(print);
    if (!data.done) return;
    const time = data.time < 1 ? "less than 1 ms" : `${Math.round(data.time)} ms`;
    if (data.crash) print({ stream: 2, text: `The program crashed: ${data.crash}\n` });
    output.dataset.hint = "The program printed nothing.";
    if (!data.crash) compare();
    finish(data.code ? `Ended with exit code ${data.code} after ${time}` : `Ran in ${time}`);
  };
}
newRunner();

// ---- Comparing with CPython and RustPython ----

const speed = $("speed"), LIMIT = 30;
// Shorter times, in milliseconds, cannot be measured.
const LEAST = 0.005;
// Below this, starting and ending a program and other work of the computer decide which
// one is faster, and that changes from one measurement to the next.
const COMPARABLE = 0.05;
// RustPython is a large download, so it only takes part if someone wants that.
let comparer, third, withThird = false;
// `measuring` is the worker that is busy, so that only ending it stops it. `measured` has
// the results for the last program, and `job` that program.
let comparison = 0, measuring, clock, job, measured = {};

function newComparer() {
  comparer?.terminate();
  comparer = new Worker("compare.js", { type: "module" });
  listen(comparer, { stage: "failed", error: "CPython could not be loaded" });
}

function newThird() {
  third?.terminate();
  third = new Worker("third.js", { type: "module" });
  listen(third, { stage: "third failed", error: "it could not be loaded" });
}

function listen(worker, failure) {
  worker.onmessage = ({ data }) => { if (data.id === comparison) showComparison(data); };
  worker.onerror = () => {
    worker.terminate();
    if (worker === comparer) comparer = undefined; else third = undefined;
    showComparison(failure);
  };
}

/// Ends a measurement, if there is one.
function interrupt() {
  clearInterval(clock);
  comparison++;
  if (measuring === comparer && comparer) newComparer();
  if (measuring === third && third) newThird();
  measuring = undefined;
}

function endComparison(text) {
  interrupt();
  measured = {};
  showBars();
  $("speed-text").textContent = text;
}

/// Measures the program that has just run.
function compare() {
  endComparison("Loading CPython (about 6 MB, only once)…");
  speed.classList.remove("old");
  if (!comparer) newComparer();
  comparer.postMessage({ id: comparison, ...job });
}

function compareThird() {
  $("speed-text").textContent = `${verdict()} Loading RustPython (about 29 MB, only once)…`;
  if (!third) newThird();
  third.postMessage({ id: comparison, source: job.source, input: job.input });
}

$("add-third").onclick = () => {
  withThird = true;
  $("add-third").hidden = true;
  $("third-race").hidden = false;
  if (measured.python && !measuring && !speed.classList.contains("old")) compareThird();
};

function duration(ms) {
  if (ms < LEAST) return `< ${LEAST * 1000} µs`;
  if (ms < 0.1) return `${Math.round(ms * 1000)} µs`;
  if (ms < 1) return `${ms.toFixed(2)} ms`;
  if (ms < 9.95) return `${ms.toFixed(1)} ms`;
  return ms < 9995 ? `${Math.round(ms)} ms` : `${(ms / 1000).toFixed(1)} s`;
}

function showBars() {
  const longest = Math.max(LEAST, ...Object.values(measured).map(({ time }) => time));
  for (const name of ["native", "python", "third"]) {
    const found = measured[name];
    $(`${name}-bar`).style.width = found ? `${(Math.max(found.time, LEAST) / longest) * 100}%` : "0";
    $(`${name}-time`).textContent = found ? `${found.unfinished ? "> " : ""}${duration(found.time)}` : "–";
  }
}

/// Says how fast rustpy is, compared with the others that are measured.
function verdict() {
  const { native } = measured, faster = [], others = [];
  const times = (ratio) => `${ratio < 9.95 ? ratio.toFixed(1) : Math.round(ratio)}×`;
  for (const [name, other] of [["CPython", measured.python], ["RustPython", measured.third]]) {
    if (!other || Math.max(native.time, other.time) < COMPARABLE) continue;
    const [a, b] = [Math.max(native.time, LEAST), Math.max(other.time, LEAST)];
    // Differences that small would change from one measurement to the next.
    const clear = Math.max(a, b) < 0.1 ? 1.25 : 1.05;
    const least = other.unfinished || native.time < LEAST ? "at least " : "";
    if (b / a >= clear) faster.push(`${least}${times(b / a)} faster than ${name}`);
    else if (other.unfinished) continue;
    else if (a / b >= clear) others.push(`${name} is ${times(a / b)} faster than rustpy.`);
    else others.push(`rustpy and ${name} take about the same time.`);
  }
  if (faster.length) others.unshift(`rustpy is ${faster.join(" and ")}.`);
  return others.join(" ") || "Too short to compare. Try a program with more to do, such as a loop.";
}

/// Shows how long a measurement already takes, and stops it after some time.
function watch(name, label) {
  const begin = performance.now();
  clock = setInterval(() => {
    const passed = performance.now() - begin;
    if (passed < 1500) return;
    measured[name] = { time: passed, unfinished: true };
    showBars();
    $("speed-text").textContent = `${label} is still running. ${verdict()}`;
    if (passed < LIMIT * 1000) return;
    interrupt();
    $("speed-text").textContent = `${verdict()} ${label} was stopped after ${LIMIT} seconds.`;
  }, 100);
}

/// Says how a result came about. `note` is about the last one.
function conclude(note = "") {
  const runs = [["rustpy", measured.native], ["CPython", measured.python], ["RustPython", measured.third]]
    .filter(([, found]) => found?.runs).map(([name, { runs }]) => `${runs === 1 ? "1 run" : `${runs} runs`} of ${name}`);
  const list = `${runs.slice(0, -1).join(", ")} and ${runs.at(-1)}`;
  $("speed-text").textContent = `${verdict()} Measured in ${list}.${note}`;
}

function showComparison(data) {
  clearInterval(clock);
  const text = $("speed-text");
  const different = " They printed different things, as programs with random numbers or times do.";
  if (data.stage === "native") {
    measuring = comparer;
    text.textContent = "Measuring rustpy…";
  } else if (data.stage === "python") {
    measured = { native: data.native };
    showBars();
    text.textContent = `Measuring CPython ${data.version}…`;
    watch("python", "CPython");
  } else if (data.stage === "done") {
    measuring = undefined;
    measured.python = data.python;
    showBars();
    if (withThird) compareThird(); else conclude(data.same ? "" : different);
  } else if (data.stage === "third") {
    measuring = third;
    text.textContent = `${verdict()} Measuring RustPython…`;
    watch("third", "RustPython");
  } else if (data.stage === "third done" || data.stage === "third failed") {
    measuring = undefined;
    delete measured.third;
    const kind = (error) => error?.split(":")[0];
    const error = data.error ?? (kind(data.third.error) !== kind(measured.python.error) && (data.third.error || "it ended without an error"));
    if (!error) measured.third = data.third;
    showBars();
    const { native, python } = measured;
    if (error) conclude(` RustPython could not run this program (${error}).`);
    else conclude(native.output === python.output && python.output === data.third.output ? "" : different);
  } else {
    measuring = undefined;
    text.textContent = `No comparison: ${data.error}.`;
  }
}

function finish(text) {
  running = false;
  button.textContent = "Run";
  ran.textContent = text;
}

function stop(text) {
  runner.terminate();
  newRunner();
  $("speed-text").textContent = "No comparison, as the program was stopped.";
  finish(text);
}

function print({ stream, text }) {
  if (!running || !text) return;
  text = text.slice(0, MOST - printed);
  printed += text.length;
  const part = document.createElement("span");
  part.className = ["", "", "errors", "typed"][stream];
  part.textContent = text;
  const atEnd = output.scrollTop + output.clientHeight >= output.scrollHeight - 8;
  output.append(part);
  if (atEnd) output.scrollTop = output.scrollHeight;
  if (printed >= MOST) stop("Stopped, because it printed too much");
}

function run() {
  if (running) stop("");
  if (compiled !== latest) {
    // Continues when the result is there.
    runNext = true;
    return;
  }
  runNext = false;
  output.classList.remove("old");
  output.dataset.hint = "";
  output.replaceChildren();
  if (!result.program) {
    running = true;
    print({ stream: 2, text: `${describe(result.error)}\n` });
    endComparison("Nothing to compare, as the program was not compiled.");
    return finish("Not compiled");
  }
  printed = 0;
  running = true;
  // Nothing else may use the processor while programs are measured.
  endComparison("Waiting for the program to end…");
  button.textContent = "Stop";
  ran.textContent = "Running…";
  job = { source: source.value, program: result.program, input: $("has-input").checked ? $("input").value : "" };
  runner.postMessage({ program: job.program, input: job.input });
}
button.onclick = () => (running ? stop("Stopped") : run());
document.addEventListener("keydown", (event) => {
  if (event.key === "Enter" && (event.ctrlKey || event.metaKey)) {
    event.preventDefault();
    if (timer) compileNow();
    run();
  }
});
$("has-input").onchange = () => {
  $("input").hidden = !$("has-input").checked;
  if ($("has-input").checked) $("input").focus();
};

source.oninput = () => {
  number();
  output.classList.add("old");
  speed.classList.add("old");
  $("examples").value = example()?.name ?? "";
  clearTimeout(timer);
  timer = setTimeout(compileNow, 150);
  latest++; // What is compiled is out of date from now on.
};
// ---- Indenting ----

/// Replaces a part of the program, so that it can be undone.
function replace(start, end, text) {
  source.setSelectionRange(start, end);
  const done = text ? document.execCommand("insertText", false, text) : start === end || document.execCommand("delete");
  if (!done) {
    source.setRangeText(text, start, end, "end");
    source.oninput();
  }
}

// Escape lets the next Tab leave the editor, for those who use only a keyboard.
let leaving = false;
source.onblur = () => { leaving = false; };
source.onkeydown = (event) => {
  const { key, shiftKey } = event;
  if (event.ctrlKey || event.metaKey || event.altKey || event.isComposing) return;
  if (key === "Escape") leaving = true;
  if (key === "Shift" || key === "Escape" || (key === "Tab" && leaving)) return;
  leaving = false;

  const { value, selectionStart: start, selectionEnd: end } = source;
  const lineStart = value.lastIndexOf("\n", start - 1) + 1;
  const before = value.slice(lineStart, start);
  if (key === "Tab" && !shiftKey && !value.slice(start, end).includes("\n")) {
    event.preventDefault();
    replace(start, end, " ".repeat(4 - (before.length % 4)));
  } else if (key === "Tab") {
    event.preventDefault();
    // A selection that ends at the start of a line does not include that line.
    const last = end > start && value[end - 1] === "\n" ? end - 1 : end;
    const next = value.indexOf("\n", last);
    const lineEnd = next < 0 ? value.length : next;
    const old = value.slice(lineStart, lineEnd);
    const lines = old.split("\n");
    const changed = lines.map((line) => (shiftKey ? line.replace(/^( {1,4}|\t)/, "") : line && `    ${line}`));
    const text = changed.join("\n");
    if (text === old) return;
    replace(lineStart, lineEnd, text);
    if (start === end) {
      const at = Math.max(lineStart, start + text.length - old.length);
      source.setSelectionRange(at, at);
    } else {
      source.setSelectionRange(lineStart, lineStart + text.length);
    }
  } else if (key === "Enter" && !shiftKey) {
    event.preventDefault();
    const indent = before.match(/^[ \t]*/)[0];
    const code = before.replace(/#.*$/, "").trim();
    const opens = code.endsWith(":");
    const closes = /^(return|pass|break|continue|raise)\b/.test(code) && !/[([{,\\]$/.test(code);
    replace(start, end, `\n${opens ? `${indent}    ` : closes ? indent.replace(/( {1,4}|\t)$/, "") : indent}`);
  } else if (key === "Backspace" && start === end && before && !before.trim() && before.endsWith(" ")) {
    event.preventDefault();
    replace(start - ((before.length - 1) % 4 + 1), start, "");
  }
};

source.onscroll = () => { gutter.scrollTop = source.scrollTop; };
$("big").onchange = () => { output.classList.add("old"); speed.classList.add("old"); compile(); };

const list = $("examples");
list.add(new Option("your own", ""));
list.options[0].hidden = true;
for (const { name } of EXAMPLES) list.add(new Option(name, name));
list.onchange = () => {
  const chosen = EXAMPLES.find((e) => e.name === list.value);
  history.replaceState(null, "", location.pathname);
  load(chosen.source, chosen.big);
  run();
};

function load(text, big) {
  source.value = text;
  $("big").checked = Boolean(big);
  source.scrollTop = 0;
  list.value = example()?.name ?? "";
  number();
  compile();
}

$("share").onclick = async () => {
  const bytes = new TextEncoder().encode(JSON.stringify([source.value, $("big").checked]));
  const hash = btoa(Array.from(bytes, (b) => String.fromCharCode(b)).join("")).replaceAll("+", "-").replaceAll("/", "_").replaceAll("=", "");
  history.replaceState(null, "", `#${hash}`);
  let done = "Link copied";
  try {
    await navigator.clipboard.writeText(location.href);
  } catch {
    done = "Link is in the address bar";
  }
  $("share").textContent = done;
  setTimeout(() => { $("share").textContent = "Copy link"; }, 2000);
};

function shared() {
  try {
    const text = atob(location.hash.slice(1).replaceAll("-", "+").replaceAll("_", "/"));
    const [code, big] = JSON.parse(new TextDecoder().decode(Uint8Array.from(text, (c) => c.charCodeAt(0))));
    if (typeof code === "string") return [code, big];
  } catch { /* Not a link of ours. */ }
}
load(...((location.hash && shared()) || [EXAMPLES[0].source, EXAMPLES[0].big]));
run();
// A link opened in the same tab only changes the address.
window.onhashchange = () => {
  const program = shared();
  if (!program) return;
  load(...program);
  run();
};
