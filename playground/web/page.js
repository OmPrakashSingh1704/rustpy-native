"use strict";
const $ = (id) => document.getElementById(id);
const source = $("source"), gutter = $("gutter"), view = $("view"), status = $("status");

const STAGES = [
  ["tokens", "Tokens", "The lexer splits the text into words, numbers and symbols."],
  ["ast", "Syntax tree", "The parser finds the structure."],
  ["ir", "IR", "Types are known now. Each function appears once for every combination of argument types it is called with, and calls that count references have been added."],
  ["clif", "Cranelift IR", "The input of the code generator: basic blocks with typed values."],
  ["asm", "Machine code", "What an executable for Linux on x86-64 contains, before linking. Names starting with py_ are functions of the runtime."],
  ["output", "Output", ""],
];
const RECORDED = "Recorded when this page was built, from the executable that the compiler makes of this example.";
const EDITED = "This page compiles programs but cannot run them. To run your own, use a Codespace or install the compiler; both links are above.";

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
    const present = key === "output" ? !error : key in result;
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
  } else if (stage === "output") {
    const known = example();
    view.textContent = known ? known.output : "";
    $("about").textContent = known ? RECORDED : EDITED;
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
function compile() {
  worker.postMessage({ id: ++latest, source: source.value, big: $("big").checked });
}
worker.onmessage = ({ data }) => {
  if (data.failed) {
    status.className = "error";
    status.textContent = `The compiler could not be loaded: ${data.failed}`;
    return;
  }
  if (data.ready || data.id !== latest) return;
  result = data.result;
  const { error, warnings = [] } = result;
  status.className = error ? "error" : "";
  status.textContent = error
    ? `${error.line ? `Line ${error.line}: ` : ""}${error.message}`
    : `Compiled in ${Math.max(1, Math.round(data.time))} ms.${warnings.map((w) => ` Warning: ${w}.`).join("")}`;
  number();
  show();
};

source.oninput = () => {
  number();
  $("examples").value = example()?.name ?? "";
  clearTimeout(timer);
  timer = setTimeout(compile, 150);
};
source.onscroll = () => { gutter.scrollTop = source.scrollTop; };
$("big").onchange = compile;

const list = $("examples");
list.add(new Option("your own", ""));
list.options[0].hidden = true;
for (const { name } of EXAMPLES) list.add(new Option(name, name));
list.onchange = () => {
  const chosen = EXAMPLES.find((e) => e.name === list.value);
  history.replaceState(null, "", location.pathname);
  load(chosen.source, chosen.big);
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
