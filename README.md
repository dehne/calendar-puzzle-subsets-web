# Calendar Puzzle Subsets Web

A small browser application for the fixed 47-square month/day calendar puzzle.
Choose one of 61 verified nine-pentomino subsets and solve any valid date.
On startup, the local month/day and `FILPNTUVY` are selected and the complete
unsolved board is shown. Only clicking Solve computes an arrangement.

## Local build and verification

Clone this repository independently. Stable Rust 1.99.1, the
`wasm32-unknown-unknown` target, and wasm-pack 0.15.1 match the original web app.
No Node.js, npm, bundler, framework, or research CLI runtime dependency is needed.

```bash
rustup target add wasm32-unknown-unknown
cargo install wasm-pack --version 0.15.1 --locked
python3 scripts/generate-subsets.py --check
cargo test --locked
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
wasm-pack build --target web --release -- --locked
python3 -m http.server 8000 --bind 127.0.0.1
```

Open http://127.0.0.1:8000/ over HTTP, not `file://`. A forced Firefox reload
(Ctrl+Shift+R) avoids stale development JavaScript. Browser tests are available
at `tests/browser.html`; they use actual Wasm with lightweight test instrumentation.

`bash scripts/assemble-site.sh` assembles only runtime assets into ignored `dist/`.
All asset URLs are relative, including the About, LICENSE, and notice links.
The same site can be served beneath `/calendar-puzzle-subsets-web/`.

## Structure and interface

- `src/board.rs`: readable fixed 7×7 label array, month/day validation, 45-cell boards.
- `src/data.rs`: strict parsing of the 61 generated subset totals.
- `src/lib.rs`: wasm-bindgen adapter calling the external generalized solver and validator.
- `app.js`, `style.css`, `index.html`: plain browser controls and 7×7 grid rendering.
- `about.html`, `LICENSE`, `THIRD_PARTY_NOTICES.md`: project and licensing information.
- `scripts/`, `tests/`, `.github/workflows/`: data generation, browser checks, deployment preparation.

`new SubsetSolver(csv)` validates the fetched static data against its compile-time
copy from the same authoritative file. `subsets()`, `months()`, `days_in_month(month)`,
and `total_solutions(id)` populate the controls. `layout_cells()` returns 49
row-major entries directly from `board::ROWS`: calendar labels, `*` for blank
physical squares, and `-` for absent positions. Markers are never displayed as text.
`solve(id, month, day)` returns
49 row-major cell strings and `nodes_visited` (a JavaScript BigInt). The selected
month/day cells contain their labels, occupied cells contain piece letters, and
the two absent bottom corners contain empty strings. Every returned tiling is
independently validated. An unsolvable selected instance is a consistency error.

The manual Solve operation measures solving, validation, and result transfer
with `performance.now()`; rendering occurs afterward. Startup and selector changes
render the complete neutral unsolved board with thin grid lines, clearing stale
solution statistics without invoking solving. Subset changes update the all-date total
immediately. Totals use BigInt formatting, without floating-point conversion.

Adjacent same-piece cells have no border. Different physical cells contribute 1px
from each side to a 2px shared boundary. Outer edges and edges facing an absent
corner contribute 2px from the physical square alone. Absent positions are transparent,
aria-hidden grid placeholders with no cell styling, labels, or borders. In the
unsolved state, physical squares own their top/left grid lines and any edge facing
outside/absent space. Each boundary is 1px, including the stepped bottom perimeter.
Both states share DOM construction and use different accessible descriptions.

## Verified static subset data

The authoritative research files are:

- `../calendar-puzzle-subsets/results/s4-subset-statistics.csv`
- `../calendar-puzzle-subsets/results/s4-solution-counts.csv`

The browser receives only `data/subsets.csv`: identifier and exact all-date total,
sorted alphabetically. `data/source/s4-subset-statistics.csv` is an audit/test snapshot,
not a browser runtime asset. `data/source/PROVENANCE.txt` records source checksums.
The default is explicitly `FILPNTUVY` (88,290), independently of dropdown order.

Regenerate/check against the original research outputs without rerunning any solver:

```bash
python3 scripts/generate-subsets.py \
  --statistics ../calendar-puzzle-subsets/results/s4-subset-statistics.csv \
  --counts ../calendar-puzzle-subsets/results/s4-solution-counts.csv \
  --screen ../calendar-puzzle-subsets/results/screen.txt --check
```

Omit `--check` to regenerate `data/subsets.csv`. If the authoritative statistics
change after a separately approved investigation, update the audit snapshot and
provenance together, then rebuild Wasm and repeat tests. No research screening,
checkpointing, counting, or statistical machinery is linked into the web adapter.

## Pinned dependency and deployment

The shared library is fetched from GitHub at the verified generalized-solver revision:

```toml
calendar_puzzle = { git = "https://github.com/dehne/calendar-puzzle.git", rev = "8543e9ab648a60926e134e0d374626079abd6eca" }
```

No sibling library checkout is needed. To update it, first publish and verify the
new library revision, update the exact `rev`, regenerate Cargo.lock, and rerun
Rust, Wasm, and browser checks. Do not change the original web app's dependency.

The Pages workflow runs on pushes to `main` and manual execution, using Rust
1.99.1, wasm-pack 0.15.1, locked dependencies, official pinned Pages actions,
minimal permissions, and a release Wasm build assembled into `dist/`.
A guard rejects local path dependencies. GitHub Pages uses GitHub Actions as
its deployment source.

- Application: https://dehne.github.io/calendar-puzzle-subsets-web/
- Source: https://github.com/dehne/calendar-puzzle-subsets-web
- Shared library: https://github.com/dehne/calendar-puzzle

## Development

Adapted from calendar-puzzle-web, Copyright (c) 2026 D. L. Ehnebuske, under MIT.
This project was developed with substantial assistance from OpenAI's ChatGPT and
Codex. The project requirements, architecture, design decisions, and acceptance
criteria were directed and reviewed by the project maintainer. Codex assisted
with implementation, testing, and refactoring.

## License

Copyright (c) 2026 D. L. Ehnebuske.

Distributed under the MIT License. See [LICENSE](LICENSE) and
[third-party notices](THIRD_PARTY_NOTICES.md).
