---cargo
[dependencies]
itertools = "*"
---

use itertools::Itertools;

fn main() {
    let input = std::fs::read_to_string("./input.txt").unwrap();
    let grid = input
        .lines()
        .map(|line| line.chars().collect())
        .collect::<Vec<Vec<_>>>();
    let mut count = 0;
    for (y, row) in grid.iter().enumerate() {
        for [(lo, &lo_c), (hi, &hi_c)] in row.iter().enumerate().array_combinations() {
            if lo_c != '#' || hi_c != '#' {
                continue;
            }
            let Some(matching_row) = grid.get(y + (hi - lo)) else {
                continue;
            };
            if matching_row[lo] == '#' && matching_row[hi] == '#' {
                count += 1;
            }
        }
    }
    dbg!(count);
}
