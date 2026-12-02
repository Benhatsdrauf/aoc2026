// We have a road with a repeating pattern red(r), orange(o), yellow(y), green(g), blue(b), and
// violet(v).

// We have a robot that gets input (program) which tells it which color of waypoint to go to next.

fn part1(input: &str) -> i64 {
    // Step 1: trim the input (drops the newline at the end)
    let trimmed_imput = input.trim();
    // keep track of current total steps and current robot position (0 = red, the start)
    let mut steps: i64 = 0;
    let mut current: i64 = 0;
    // Step 2: loop through the instructions
    for c in trimmed_imput.chars() {
        // the color's spot in one round of the road, e.g. 'y' -> 2
        let target = "roygbv".find(c).unwrap() as i64;
        // steps forward from current to target; rem_euclid wraps negatives (-3 -> 3), % would not
        let mut dist = (target - current).rem_euclid(6);
        // same color: the robot can't stay, it walks a full round to the next one
        if dist == 0 {
            dist = 6
        }
        steps += dist;
        // the robot now stands on the target color
        current = target;
    }
    steps
}

fn part2(input: &str) -> i64 {
    // Step 1: put the instructions in a list so we can sort them
    let mut chars: Vec<char> = input.trim().chars().collect();
    // Step 2: sort into the "furthest move" order. Same color is 6 steps, one color back is 5,
    // and so on, so starting on red: use up all r, then go one color back each time (v, b, g, y, o)
    chars.sort_by_key(|&c| "rvbgyo".find(c).unwrap());
    // Step 3: turn the list back into text and walk it with the part 1 rules
    let rearranged: String = chars.into_iter().collect();
    part1(&rearranged)
}

fn main() {
    let input = std::fs::read_to_string("input/day02.txt")
        .expect("save your puzzle input to input/day02.txt");
    println!("part 1: {}", part1(&input));
    println!("part 2: {}", part2(&input));
}
