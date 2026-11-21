// SPDX-License-Identifier: MIT
use calendar_puzzle::Pentomino;
pub(crate) const DEFAULT: &str = "FILPNTUVY";
pub(crate) const VERIFIED: &str = include_str!("../data/subsets.csv");

pub(crate) struct Subset {
    pub id: String,
    pub pieces: [Pentomino; 9],
    pub total: u64,
}
fn pieces(id: &str) -> Result<[Pentomino; 9], String> {
    if id.len() != 9 || !id.is_ascii() {
        return Err("A subset must have nine distinct standard pentomino letters".into());
    }
    let mut selected = Vec::new();
    for label in id.chars() {
        let p = Pentomino::ALL
            .into_iter()
            .find(|p| format!("{p:?}") == label.to_string())
            .ok_or_else(|| format!("Unknown pentomino '{label}'"))?;
        if selected.contains(&p) {
            return Err(format!("Duplicate pentomino '{label}'"));
        }
        selected.push(p);
    }
    let canonical = Pentomino::ALL
        .into_iter()
        .filter(|p| selected.contains(p))
        .map(|p| format!("{p:?}"))
        .collect::<String>();
    if canonical != id {
        return Err(format!("Subset '{id}' is not in canonical piece order"));
    }
    Ok(selected.try_into().unwrap())
}

pub(crate) fn parse(text: &str) -> Result<Vec<Subset>, String> {
    let mut lines = text.lines();
    if lines.next() != Some("subset,total_solutions") {
        return Err("Subset data has an invalid CSV header".into());
    }
    let mut result: Vec<Subset> = Vec::new();
    for (i, line) in lines.enumerate() {
        let fields: Vec<_> = line.split(',').collect();
        if fields.len() != 2 {
            return Err(format!("Malformed subset data on row {}", i + 2));
        }
        let id = fields[0];
        let selected = pieces(id)?;
        if result.last().is_some_and(|last| last.id.as_str() >= id) {
            return Err("Subset data must be distinct and alphabetically sorted".into());
        }
        let total = if fields[1].bytes().all(|b| b.is_ascii_digit()) {
            fields[1].parse::<u64>().ok().filter(|&n| n > 0)
        } else {
            None
        }
        .ok_or("Subset totals must be positive exact integers")?;
        result.push(Subset {
            id: id.into(),
            pieces: selected,
            total,
        });
    }
    if result.len() != 61 {
        return Err(format!("Expected exactly 61 subsets, got {}", result.len()));
    }
    let best = result.iter().max_by_key(|s| s.total).unwrap();
    if best.id != DEFAULT || result.iter().filter(|s| s.total == best.total).count() != 1 {
        return Err("The default subset must be the unique highest-total subset".into());
    }
    // One authoritative generated file, embedded at build time and fetched at runtime.
    // Reject altered-but-plausible data, not just malformed CSV.
    if text != VERIFIED {
        return Err("Subset data does not match the verified S4 dataset".into());
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn generated_choices_match_the_recorded_s4_source_exactly() {
        let choices = parse(VERIFIED).unwrap();
        let source = include_str!("../data/source/s4-subset-statistics.csv");
        let mut expected: Vec<_> = source
            .lines()
            .skip(1)
            .map(|line| {
                let fields: Vec<_> = line.split(',').collect();
                assert!(fields[1].parse::<u64>().unwrap() > 0);
                (fields[0].to_owned(), fields[7].parse::<u64>().unwrap())
            })
            .collect();
        expected.sort();
        assert_eq!(
            choices
                .iter()
                .map(|s| (s.id.clone(), s.total))
                .collect::<Vec<_>>(),
            expected
        );
        assert_eq!(choices.len(), 61);
        let default = choices.iter().find(|s| s.id == DEFAULT).unwrap();
        assert_eq!(default.total, 88290);
        assert!(
            choices
                .iter()
                .filter(|s| s.id != DEFAULT)
                .all(|s| s.total < default.total)
        );
    }
    #[test]
    fn invalid_piece_identifiers_and_malformed_or_modified_data_are_errors() {
        for id in [
            "FILPNTUV",
            "FILPNTUVF",
            "FILPNTUV?",
            "filpntuvy",
            "YVUTNPLIF",
        ] {
            assert!(pieces(id).is_err(), "{id}");
        }
        assert!(parse("").is_err());
        assert!(parse(&VERIFIED.replacen("88290", "88291", 1)).is_err());
        assert!(parse(&VERIFIED.replacen("88290", "0", 1)).is_err());
        assert!(parse(&VERIFIED.replacen("88290", "88.290", 1)).is_err());
        let mut rows: Vec<_> = VERIFIED.lines().collect();
        rows.swap(1, 2);
        assert!(parse(&(rows.join("\n") + "\n")).is_err());
        rows[1] = rows[2];
        assert!(parse(&(rows.join("\n") + "\n")).is_err());
        assert!(parse(&VERIFIED.lines().take(61).collect::<Vec<_>>().join("\n")).is_err());
    }
}
