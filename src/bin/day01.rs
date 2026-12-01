#[allow(unused_imports)]
use itertools::Itertools;
use std::collections::HashMap;

const DAY: u8 = 1;

// Change the return types (u64, i64, usize, String...) to whatever the puzzle needs.

fn parse(input: &str) -> Result<Vec<i64>, std::num::ParseIntError> {
    input.lines().map(str::parse).collect()
}

fn part1(input: &str) -> i64 {
    let _data = parse(input).unwrap();
    let mut counts = HashMap::new();
    for item in &_data {
        *counts.entry(item).or_insert(0) += 1;
    }
    let top_three_mul = counts
        .iter()
        .sorted_by(|a, b| b.1.cmp(a.1))
        .take(3)
        .map(|(value, _)| **value)
        .product::<i64>();
    top_three_mul
}

fn part2(input: &str) -> i64 {
    let _data = parse(input).unwrap();
    let mut counts = HashMap::new();
    for item in &_data {
        *counts.entry(item).or_insert(0) += 1;
    }
    let bottom_three_mul = counts
        .iter()
        .k_smallest_by_key(3, |(_, count)| *count)
        .map(|(&value, _)| value)
        .product::<i64>();
    bottom_three_mul
}

fn main() {
    let input = aoc::read_input(DAY);
    aoc::run("part 1", || part1(&input));
    aoc::run("part 2", || part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    // Paste the example from the puzzle text between the quotes.
    // The backslash after the opening quote skips the first newline.
    const EXAMPLE: &str = "\
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), 186276);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), 193050);
    }
}
