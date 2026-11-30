// SPDX-License-Identifier: MIT
//! Fixed month/day geometry and a small browser adapter to the external solver.
mod board;
mod data;
use calendar_puzzle::{
    Board, Pentomino, Placement,
    calendar::{MONTH_LENGTHS, MONTHS},
    solve_with_pieces_and_stats, validate_solution_with_pieces,
};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub struct SubsetSolver {
    choices: Vec<data::Subset>,
}

#[wasm_bindgen]
impl SubsetSolver {
    #[wasm_bindgen(constructor)]
    pub fn new(text: &str) -> Result<SubsetSolver, JsValue> {
        Self::parse(text).map_err(js_error)
    }
    pub fn subsets(&self) -> Vec<String> {
        self.choices.iter().map(|s| s.id.clone()).collect()
    }
    pub fn months(&self) -> Vec<String> {
        MONTHS.iter().map(|s| (*s).into()).collect()
    }
    /// 49 row-major entries from the fixed board: labels, `*` for blank physical
    /// squares, and `-` for absent positions. Neither marker is display text.
    pub fn layout_cells(&self) -> Vec<String> {
        board::ROWS
            .iter()
            .flatten()
            .map(|label| (*label).into())
            .collect()
    }
    pub fn days_in_month(&self, month: &str) -> Result<u8, JsValue> {
        MONTHS
            .iter()
            .position(|&s| s == month)
            .map(|i| MONTH_LENGTHS[i])
            .ok_or_else(|| js_error(format!("Unrecognized month '{month}'")))
    }
    pub fn total_solutions(&self, id: &str) -> Result<u64, JsValue> {
        self.choice(id).map(|s| s.total).map_err(js_error)
    }
    pub fn solve(&self, id: &str, month: &str, day: &str) -> Result<CalendarSolution, JsValue> {
        self.solve_date(id, month, day).map_err(js_error)
    }
}
impl SubsetSolver {
    fn parse(text: &str) -> Result<Self, String> {
        Ok(Self {
            choices: data::parse(text)?,
        })
    }
    fn choice(&self, id: &str) -> Result<&data::Subset, String> {
        self.choices
            .iter()
            .find(|s| s.id == id)
            .ok_or_else(|| format!("Unrecognized or unverified subset '{id}'"))
    }
    fn solve_date(&self, id: &str, month: &str, day: &str) -> Result<CalendarSolution, String> {
        let choice = self.choice(id)?;
        let date = board::Date::parse(month, day)?;
        let board = date.board()?;
        let (solution, stats) =
            solve_with_pieces_and_stats(&board, &choice.pieces).map_err(|e| e.to_string())?;
        let solution = solution.ok_or_else(|| {
            format!("Consistency error: verified subset {id} has no tiling for {month} {day}")
        })?;
        let mut cells = encode_solution(&board, &choice.pieces, &solution)?;
        let (x, y) = board::position(month);
        cells[y * 7 + x] = month.into();
        let (x, y) = board::position(&date.day.to_string());
        cells[y * 7 + x] = date.day.to_string();
        Ok(CalendarSolution {
            cells,
            nodes_visited: stats.nodes_visited,
        })
    }
}
#[wasm_bindgen]
pub struct CalendarSolution {
    cells: Vec<String>,
    nodes_visited: u64,
}
#[wasm_bindgen]
impl CalendarSolution {
    /// 49 row-major strings: piece letters, selected date labels, and two empty absent corners.
    #[wasm_bindgen(getter)]
    pub fn cells(&self) -> Vec<String> {
        self.cells.clone()
    }
    /// JavaScript BigInt; never rounded through a floating-point conversion.
    #[wasm_bindgen(getter)]
    pub fn nodes_visited(&self) -> u64 {
        self.nodes_visited
    }
}
fn js_error(message: String) -> JsValue {
    JsValue::from_str(&message)
}
fn encode_solution(
    board: &Board,
    pieces: &[Pentomino],
    solution: &[Placement],
) -> Result<Vec<String>, String> {
    validate_solution_with_pieces(board, solution, pieces)
        .map_err(|e| format!("Solution validation failed: {e}"))?;
    let mut cells = vec![String::new(); board.cell_count()];
    for p in solution {
        let label = format!("{:?}", p.piece);
        for (i, cell) in cells.iter_mut().enumerate() {
            if p.mask & (1u64 << i) != 0 {
                *cell = label.clone();
            }
        }
    }
    Ok(cells)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn layout_cells_are_the_authoritative_board_in_row_major_order() {
        let solver = SubsetSolver::parse(data::VERIFIED).unwrap();
        let cells = solver.layout_cells();
        assert_eq!(cells.len(), 49);
        for (index, &label) in board::ROWS.iter().flatten().enumerate() {
            assert_eq!(cells[index], label);
            if label != "*" && label != "-" {
                let (x, y) = board::position(label);
                assert_eq!(index, y * 7 + x);
            }
        }
        assert_eq!(cells.iter().filter(|label| *label == "*").count(), 4);
        assert_eq!(cells.iter().filter(|label| *label == "-").count(), 2);
        for index in [3, 10, 43, 47] {
            assert_eq!(cells[index], "*");
        }
        for index in [42, 48] {
            assert_eq!(cells[index], "-");
        }
        assert_eq!(
            cells
                .iter()
                .filter(|label| *label != "*" && *label != "-")
                .count(),
            43
        );
        assert_eq!(solver.layout_cells(), cells);
    }

    #[test]
    fn representative_subsets_dates_solve_and_encoded_placements_validate() {
        let solver = SubsetSolver::parse(data::VERIFIED).unwrap();
        for subset in [&solver.choices[0].id, data::DEFAULT, "ILPNUWXYZ"] {
            for (month, day) in [("Jan", "1"), ("Feb", "29"), ("Jun", "30"), ("Dec", "31")] {
                let result = solver.solve_date(subset, month, day).unwrap();
                let choice = solver.choice(subset).unwrap();
                assert_eq!(result.cells.len(), 49);
                assert!(result.nodes_visited >= 10);
                assert_eq!(result.cells.iter().filter(|s| s.is_empty()).count(), 2);
                assert_eq!(result.cells[42], "");
                assert_eq!(result.cells[48], "");
                let date = board::Date::parse(month, day).unwrap();
                let board = date.board().unwrap();
                let placements: Vec<_> = choice
                    .pieces
                    .iter()
                    .map(|&p| {
                        let mask = result
                            .cells
                            .iter()
                            .enumerate()
                            .filter(|(_, s)| **s == format!("{p:?}"))
                            .fold(0, |m, (i, _)| m | (1u64 << i));
                        assert_eq!(mask.count_ones(), 5);
                        Placement { piece: p, mask }
                    })
                    .collect();
                validate_solution_with_pieces(&board, &placements, &choice.pieces).unwrap();
                let (x, y) = board::position(month);
                assert_eq!(result.cells[y * 7 + x], month);
                let (x, y) = board::position(day);
                assert_eq!(result.cells[y * 7 + x], day);
                for p in Pentomino::ALL {
                    assert_eq!(
                        result
                            .cells
                            .iter()
                            .filter(|s| **s == format!("{p:?}"))
                            .count(),
                        if choice.pieces.contains(&p) { 5 } else { 0 }
                    );
                }
                let original = solve_with_pieces_and_stats(&board, &choice.pieces).unwrap();
                assert_eq!(result.nodes_visited, original.1.nodes_visited);
            }
        }
    }
    #[test]
    fn corruption_is_rejected_before_display_and_bad_requests_are_errors() {
        let solver = SubsetSolver::parse(data::VERIFIED).unwrap();
        let choice = solver.choice(data::DEFAULT).unwrap();
        let board = board::Date::parse("Jan", "1").unwrap().board().unwrap();
        let mut tiling = solve_with_pieces_and_stats(&board, &choice.pieces)
            .unwrap()
            .0
            .unwrap();
        assert!(encode_solution(&board, &choice.pieces, &tiling[..8]).is_err());
        tiling[1] = tiling[0];
        assert!(encode_solution(&board, &choice.pieces, &tiling).is_err());
        for (s, m, d) in [
            ("FILPNTUVF", "Jan", "1"),
            ("bad", "Jan", "1"),
            (data::DEFAULT, "bad", "1"),
            (data::DEFAULT, "Feb", "30"),
            (data::DEFAULT, "Apr", "31"),
        ] {
            assert!(solver.solve_date(s, m, d).is_err());
        }
    }
}
