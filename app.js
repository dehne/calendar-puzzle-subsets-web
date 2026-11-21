// SPDX-License-Identifier: MIT
const status = document.getElementById("status");
const grid = document.getElementById("solution");
const form = document.getElementById("date-form");
const controls = document.getElementById("date-controls");
const subset = document.getElementById("subset");
const total = document.getElementById("subset-total");
const month = document.getElementById("month");
const day = document.getElementById("day");
const button = document.getElementById("solve");
let solver;

function setStatus(state, message) {
  status.textContent = message;
  status.dataset.state = state;
}

function showError(error) {
  grid.replaceChildren();
  grid.removeAttribute("aria-label");
  setStatus("error", `Error: ${error instanceof Error ? error.message : String(error)}`);
  console.error(error);
}

function fillOptions(select, values) {
  select.replaceChildren(...values.map((value) => {
    const option = document.createElement("option");
    option.value = String(value);
    option.textContent = String(value);
    return option;
  }));
}

function updateDays(selectedDay = Number(day.value)) {
  const lastDay = solver.days_in_month(month.value);
  fillOptions(day, Array.from({ length: lastDay }, (_, i) => i + 1));
  day.value = String(Math.min(Math.max(selectedDay, 1), lastDay));
}

function selectionChanged() {
  grid.replaceChildren();
  grid.removeAttribute("aria-label");
  setStatus("ready", "Selection changed. Click Solve to find its arrangement.");
}

function isPentomino(label) {
  return label.length === 1 && "FILPNTUVWXYZ".includes(label);
}

// Shared physical edges contribute 1px per neighbor (2px total). Outside and
// absent-square edges contribute 2px from the physical square alone.
function borderWidths(cells, index) {
  const row = Math.floor(index / 7);
  const column = index % 7;
  return [row === 0 ? -1 : index - 7, column === 6 ? -1 : index + 1,
    row === 6 ? -1 : index + 7, column === 0 ? -1 : index - 1].map(neighbor => {
      if (neighbor < 0 || cells[neighbor] === "") return 2;
      return isPentomino(cells[index]) && cells[index] === cells[neighbor] ? 0 : 1;
    });
}

function render(cells) {
  if (cells.length !== 49 || cells[42] !== "" || cells[48] !== ""
      || cells.filter(cell => cell === "").length !== 2) {
    throw new Error("The solver returned invalid board display data.");
  }
  const fragment = document.createDocumentFragment();
  for (const [index, label] of cells.entries()) {
    const cell = document.createElement("div");
    if (label === "") {
      cell.className = "absent";
      cell.setAttribute("aria-hidden", "true");
    } else {
      cell.className = isPentomino(label) ? `cell piece-${label}` : "cell excluded";
      cell.style.borderWidth = borderWidths(cells, index).map(width => `${width}px`).join(" ");
      cell.textContent = label;
    }
    fragment.append(cell);
  }
  grid.replaceChildren(fragment);
  grid.setAttribute("aria-label", `Solution for ${subset.value}, ${month.value} ${day.value}: 47 physical squares in a 7 by 7 field`);
}

function updateTotal() {
  total.textContent = "";
  total.textContent = `Total solutions across all 366 dates: ${solver.total_solutions(subset.value).toLocaleString()}`;
}

function solveSelectedDate() {
  if (!solver || button.disabled) return;
  button.disabled = true;
  grid.replaceChildren();
  grid.removeAttribute("aria-label");
  let result;
  try {
    const start = performance.now();
    result = solver.solve(subset.value, month.value, day.value);
    const cells = result.cells;
    const nodes = result.nodes_visited;
    const elapsed = performance.now() - start;
    const diagnostics = `${nodes.toLocaleString()} search nodes · ${elapsed.toFixed(2)} ms`;
    render(cells);
    setStatus("success", `SOLVED · ${subset.value} · ${month.value} ${day.value} · ${diagnostics}`);
  } catch (error) {
    showError(error);
  } finally {
    result?.free();
    button.disabled = false;
  }
}

form.addEventListener("submit", (event) => {
  event.preventDefault();
  solveSelectedDate();
});

try {
  // Keep import and fetch inside the try block so initialization failures are visible.
  const { default: init, SubsetSolver } = await import("./pkg/calendar_puzzle_subsets_web.js");
  await init();
  const response = await fetch("./data/subsets.csv");
  if (!response.ok) throw new Error(`Could not load subset data: HTTP ${response.status}`);
  solver = new SubsetSolver(await response.text());
  fillOptions(subset, solver.subsets());
  subset.value = "FILPNTUVY";
  updateTotal();
  fillOptions(month, solver.months());
  const today = new Date();
  month.selectedIndex = today.getMonth();
  updateDays(today.getDate());
  month.addEventListener("change", () => {
    try {
      updateDays();
      selectionChanged();
    } catch (error) { showError(error); }
  });
  subset.addEventListener("change", () => {
    try { updateTotal(); selectionChanged(); } catch (error) { showError(error); }
  });
  day.addEventListener("change", selectionChanged);
  controls.disabled = false;
  button.disabled = false;
  solveSelectedDate();
} catch (error) {
  solver?.free();
  solver = undefined;
  showError(error);
}
