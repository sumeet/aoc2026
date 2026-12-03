fn main() {
    let mut waypoints = std::iter::repeat(['o', 'y', 'g', 'b', 'v', 'r']).flatten();
    let input = std::fs::read_to_string("./input.txt").unwrap();
    let mut count = 0;
    for c in input.trim().chars() {
        waypoints.find(|&w| {
            count += 1;
            w == c
        });
    }
    println!("part 1: {}", count);

    let mut waypoints = std::iter::repeat(['o', 'y', 'g', 'b', 'v', 'r']).flatten();
    let mut chars = input.trim().chars().collect::<Vec<_>>();
    count = 0;
    while !chars.is_empty() {
        let top_c = *chars
            .iter()
            .max_by_key(|&&c| {
                let mut count = 0;
                waypoints.clone().find(|&w| {
                    count += 1;
                    w == c
                });
                count
            })
            .unwrap();
        let pos = chars.iter().position(|&c| c == top_c).unwrap();
        chars.remove(pos);
        waypoints.find(|&w| {
            count += 1;
            w == top_c
        });
    }
    println!("part 2: {count}");
}
