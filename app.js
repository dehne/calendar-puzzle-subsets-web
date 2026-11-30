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
let layoutCells;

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
  render(layoutCells, false);
  setStatus("ready", "Choose a subset and date, then click Solve to see an arrangement.");
}

function isPentomino(label) {
  return label.length === 1 && "FILPNTUVWXYZ".includes(label);
}

// Solved shared edges contribute 1px per neighbor (2px total). Unsolved
// squares own their top/left edges, plus any edge facing outside/absent space.
function borderWidths(cells, index, solved) {
  const row = Math.floor(index / 7);
  const column = index % 7;
  const absent = solved ? "" : "-";
  return [row === 0 ? -1 : index - 7, column === 6 ? -1 : index + 1,
    row === 6 ? -1 : index + 7, column === 0 ? -1 : index - 1].map((neighbor, side) => {
      if (neighbor < 0 || cells[neighbor] === absent) return solved ? 2 : 1;
      if (!solved) return side === 0 || side === 3 ? 1 : 0;
      return isPentomino(cells[index]) && cells[index] === cells[neighbor] ? 0 : 1;
    });
}

function render(cells, solved = true) {
  const absent = solved ? "" : "-";
  if (cells.length !== 49 || cells.some((label, index) =>
    (label === absent) !== (layoutCells[index] === "-"))) {
    throw new Error("The solver returned invalid board display data.");
  }
  const fragment = document.createDocumentFragment();
  for (const [index, label] of cells.entries()) {
    const cell = document.createElement("div");
    if (label === absent) {
      cell.className = "absent";
      cell.setAttribute("aria-hidden", "true");
    } else {
      cell.className = !solved ? "cell unplaced"
        : isPentomino(label) ? `cell piece-${label}` : "cell excluded";
      cell.style.borderWidth = borderWidths(cells, index, solved).map(width => `${width}px`).join(" ");
      cell.textContent = !solved && label === "*" ? "" : label;
    }
    fragment.append(cell);
  }
  grid.replaceChildren(fragment);
  grid.setAttribute("aria-label", solved
    ? `Solution for ${subset.value}, ${month.value} ${day.value}: 47 physical squares in a 7 by 7 field`
    : "Unsolved calendar puzzle: 47 physical squares in a 7 by 7 field, two absent bottom corners");
}

function updateTotal() {
  total.textContent = "";
  total.textContent = `Total solutions across all 366 dates: ${solver.total_solutions(subset.value).toLocaleString()}`;
}

function solveSelectedDate() {
  if (!solver || button.disabled) return;
  button.disabled = true;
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
  layoutCells = solver.layout_cells();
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
  selectionChanged();
  controls.disabled = false;
  button.disabled = false;
} catch (error) {
  solver?.free();
  solver = undefined;
  showError(error);
}
