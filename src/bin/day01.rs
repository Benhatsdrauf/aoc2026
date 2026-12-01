use std::collections::HashMap;

fn part1(input: &str) -> u64 {
    // Step 1: count how often each ID appears, e.g. 57 -> 6
    let mut id_counts: HashMap<u64, u64> = HashMap::new();
    for line in input.lines() {
        let id: u64 = line.trim().parse().unwrap();
        // get this ID's count (starting at 0 if new), then add 1 to it
        *id_counts.entry(id).or_insert(0) += 1;
    }

    // Step 2: turn the map into a list of (id, count) pairs, so we keep both
    let mut pairs: Vec<(u64, u64)> = id_counts.into_iter().collect();

    // Step 3: sort by count, biggest first (Reverse flips the order)
    pairs.sort_by_key(|a| std::cmp::Reverse(a.1));

    // Step 4: take the top 3 and multiply their IDs (.0 is the id, .1 the count)
    pairs.iter().take(3).map(|pair| pair.0).product()
}

fn part2(input: &str) -> u64 {
    // Step 1: count how often each ID appears, e.g. 57 -> 6
    let mut id_counts: HashMap<u64, u64> = HashMap::new();
    for line in input.lines() {
        let id: u64 = line.trim().parse().unwrap();
        // get this ID's count (starting at 0 if new), then add 1 to it
        *id_counts.entry(id).or_insert(0) += 1;
    }

    // Step 2: turn the map into a list of (id, count) pairs, so we keep both
    let mut pairs: Vec<(u64, u64)> = id_counts.into_iter().collect();

    // Step 3: sort by count, smallest first (ascending)
    pairs.sort_by_key(|a| a.1);

    // Step 4: take the 3 least common and multiply their IDs (.0 is the id, .1 the count)
    pairs.iter().take(3).map(|pair| pair.0).product()
}

fn main() {
    let input = std::fs::read_to_string("input/day01.txt")
        .expect("save your puzzle input to input/day01.txt");
    println!("part 1: {}", part1(&input));
    println!("part 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str =
        "57\n57\n55\n57\n76\n78\n57\n45\n43\n78\n43\n76\n43\n78\n57\n45\n57\n76\n43\n43\n76";

    #[test]
    fn example() {
        assert_eq!(part1(EXAMPLE), 186276);
    }
}
