---cargo
package.edition = "2024"
[dependencies]
itertools = "*"
---

use std::collections::HashSet;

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
    println!("part 1: {count}");

    let grid = input
        .lines()
        .enumerate()
        .flat_map(|(y, line)| {
            line.chars()
                .enumerate()
                .map(move |(x, c)| ((x as isize, y as isize), c))
        })
        .collect::<std::collections::HashMap<_, _>>();
    let mut found = HashSet::new();
    for [(&(lo_x, lo_y), &lo_c), (&(hi_x, hi_y), &hi_c)] in grid.iter().array_combinations() {
        if hi_c != '#' || lo_c != '#' {
            continue;
        }
        let (dx, dy) = (hi_x - lo_x, hi_y - lo_y);
        let (cx, cy) = (lo_x - dy, lo_y + dx);
        if grid.get(&(cx, cy)) != Some(&'#') {
            continue;
        }
        let (last_x, last_y) = (cx + dx, cy + dy);
        if grid.get(&(last_x, last_y)) != Some(&'#') {
            continue;
        }
        let mut points = [(lo_x, lo_y), (hi_x, hi_y), (cx, cy), (last_x, last_y)];
        points.sort();
        found.insert(points);
        
    }
    println!("part 2: {}", found.len());
}
