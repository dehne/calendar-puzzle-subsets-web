// SPDX-License-Identifier: MIT
// Test-only instrumentation of the actual module and real Rust/Wasm solver.
const scenario = JSON.parse(frameElement.dataset.scenario);
const NativeDate = Date;
window.Date = class extends NativeDate {
  constructor(...args) { super(...(args.length ? args : scenario.date)); }
  getUTCMonth() { throw new Error("Use local month"); }
  getUTCDate() { throw new Error("Use local day"); }
};
window.checks = { calls: [], errors: [], scenario,
  initiallyDisabled: document.getElementById("solve").disabled && document.getElementById("date-controls").disabled };
console.error = error => checks.errors.push(String(error));
const { SubsetSolver } = await import("../pkg/calendar_puzzle_subsets_web.js");
const solve = SubsetSolver.prototype.solve;
SubsetSolver.prototype.solve = function (...args) {
  if (document.getElementById("date-controls").disabled) throw new Error("Solve before ready");
  checks.calls.push(args);
  if (scenario.failure === "solve") throw new Error("Test solver failure");
  if (scenario.failure === "wire") return { cells: ["bad"], nodes_visited: 1n, free() {} };
  return solve.apply(this, args);
};
const layoutCells = SubsetSolver.prototype.layout_cells;
SubsetSolver.prototype.layout_cells = function () {
  if (scenario.failure === "layout") throw new Error("Test layout accessor failure");
  const cells = scenario.failure === "layout-wire" ? ["bad"] : layoutCells.call(this);
  checks.layout = cells;
  return cells;
};
const fetchOriginal = window.fetch;
window.fetch = (input, options) => {
  const path = String(input);
  if (scenario.failure === "wasm" && path.endsWith(".wasm")) throw new Error("Test Wasm loading failure");
  if (path.endsWith("subsets.csv")) {
    if (scenario.failure === "missing") return Promise.resolve(new Response("", { status: 404 }));
    if (scenario.failure === "data") return Promise.resolve(new Response("subset,total_solutions\n"));
    if (scenario.failure === "altered") return fetchOriginal(input, options).then(async r => new Response((await r.text()).replace("88290", "88291")));
  }
  return fetchOriginal(input, options);
};
try { await import("../app.js"); } finally { checks.complete = true; }
