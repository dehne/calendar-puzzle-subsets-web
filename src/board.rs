// SPDX-License-Identifier: MIT
use calendar_puzzle::{
    Board,
    calendar::{MONTH_LENGTHS, MONTHS},
};

pub(crate) const ROWS: [[&str; 7]; 7] = [
    ["Jan", "Feb", "Mar", "*", "Apr", "May", "Jun"],
    ["Jul", "Aug", "Sep", "*", "Oct", "Nov", "Dec"],
    ["1", "2", "3", "4", "5", "6", "7"],
    ["8", "9", "10", "11", "12", "13", "14"],
    ["15", "16", "17", "18", "19", "20", "21"],
    ["22", "23", "24", "25", "26", "27", "28"],
    ["-", "*", "29", "30", "31", "*", "-"],
];
pub(crate) const ABSENT: [(usize, usize); 2] = [(0, 6), (6, 6)];

pub(crate) fn position(label: &str) -> (usize, usize) {
    let index = ROWS
        .iter()
        .flatten()
        .position(|&value| value == label)
        .expect("validated calendar label");
    (index % 7, index / 7)
}

pub(crate) struct Date {
    pub month: usize,
    pub day: u8,
}
impl Date {
    pub fn parse(month: &str, day: &str) -> Result<Self, String> {
        let month = MONTHS
            .iter()
            .position(|&label| label == month)
            .ok_or_else(|| format!("Unrecognized month '{month}'"))?;
        let day = day
            .parse::<u8>()
            .ok()
            .filter(|&n| n >= 1 && n <= MONTH_LENGTHS[month])
            .ok_or_else(|| {
                format!(
                    "Invalid day '{day}' for {}: expected 1 through {}",
                    MONTHS[month], MONTH_LENGTHS[month]
                )
            })?;
        Ok(Self { month, day })
    }
    pub fn exclusions(&self) -> [(usize, usize); 4] {
        [
            ABSENT[0],
            ABSENT[1],
            position(MONTHS[self.month]),
            position(&self.day.to_string()),
        ]
    }
    pub fn board(&self) -> Result<Board, String> {
        let board = Board::with_excluded(7, 7, self.exclusions()).map_err(|e| e.to_string())?;
        if board.required_mask().count_ones() != 45 {
            return Err("Calendar board must have 45 required cells".into());
        }
        Ok(board)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_label_and_physical_cell_has_the_correct_position() {
        assert_eq!(ROWS.iter().flatten().filter(|&&x| x == "-").count(), 2);
        assert_eq!(ROWS.iter().flatten().filter(|&&x| x == "*").count(), 4);
        for (month, expected) in MONTHS.iter().zip([
            (0, 0),
            (1, 0),
            (2, 0),
            (4, 0),
            (5, 0),
            (6, 0),
            (0, 1),
            (1, 1),
            (2, 1),
            (4, 1),
            (5, 1),
            (6, 1),
        ]) {
            assert_eq!(ROWS.iter().flatten().filter(|&&x| x == *month).count(), 1);
            assert_eq!(position(month), expected);
        }
        for d in 1..=31 {
            let expected = if d <= 28 {
                ((d - 1) % 7, 2 + (d - 1) / 7)
            } else {
                (d - 27, 6)
            };
            assert_eq!(position(&d.to_string()), expected);
            assert_eq!(
                ROWS.iter()
                    .flatten()
                    .filter(|&&x| x == d.to_string())
                    .count(),
                1
            );
        }
        assert_eq!(ABSENT, [(0, 6), (6, 6)]);
    }
    #[test]
    fn all_366_dates_leave_45_cells_and_keep_unlabeled_squares() {
        let mut count = 0;
        for (m, length) in MONTHS.iter().zip(MONTH_LENGTHS) {
            for d in 1..=length {
                let date = Date::parse(m, &d.to_string()).unwrap();
                let board = date.board().unwrap();
                assert_eq!((board.width(), board.height()), (7, 7));
                assert_eq!(board.required_mask().count_ones(), 45);
                for (x, y) in date.exclusions() {
                    assert!(!board.is_required(x, y).unwrap());
                }
                for (x, y) in [(3, 0), (3, 1), (1, 6), (5, 6)] {
                    assert!(board.is_required(x, y).unwrap());
                }
                count += 1;
            }
        }
        assert_eq!(count, 366);
        for (m, d) in [
            ("Bad", "1"),
            ("Feb", "30"),
            ("Apr", "31"),
            ("Jan", "0"),
            ("Jan", "-1"),
            ("Jan", "x"),
        ] {
            assert!(Date::parse(m, d).is_err());
        }
    }
}
