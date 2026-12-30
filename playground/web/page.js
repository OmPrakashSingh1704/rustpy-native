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
    finish(data.code ? `Ended with exit code ${data.code} after ${time}` : `Ran in ${time}`);
  };
}
newRunner();

function finish(text) {
  running = false;
  button.textContent = "Run";
  ran.textContent = text;
}

function stop(text) {
  runner.terminate();
  newRunner();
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
    return finish("Not compiled");
  }
  printed = 0;
  running = true;
  button.textContent = "Stop";
  ran.textContent = "Running…";
  runner.postMessage({ program: result.program, input: $("has-input").checked ? $("input").value : "" });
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
$("big").onchange = () => { output.classList.add("old"); compile(); };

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

$("speed-about").textContent = `Not measured in your browser: these are the best of ${SPEED.rounds} runs of each program on ${SPEED.system}, with CPython ${SPEED.python}. The times include starting the program.`;
const longest = Math.max(...SPEED.results.map((r) => r.python));
for (const { name, about, python, native } of SPEED.results) {
  const row = $("speed-rows").insertRow();
  const bar = (kind, label, time) => `<div class="${kind}" style="width:${(time / longest) * 100}%" title="${label}: ${time} ms"></div>`;
  row.innerHTML = `<th scope="row">${name}<small>${about}</small></th>
    <td class="bars">${bar("native", "rustpy", native)}${bar("python", "CPython", python)}</td>
    <td class="number">${python} ms</td><td class="number">${native} ms</td>
    <td class="number"><strong>${(python / native).toFixed(1)}x</strong></td>`;
}
