#[allow(unused_imports)]
use itertools::Itertools;

const DAY: u8 = 0;

// Change the return types (u64, i64, usize, String...) to whatever the puzzle needs.

fn parse(input: &str) -> Vec<&str> {
    input.lines().collect()
}

fn part1(input: &str) -> u64 {
    let _data = parse(input);
    todo!()
}

fn part2(input: &str) -> u64 {
    let _data = parse(input);
    todo!()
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
";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), 0);
    }

    #[test]
    #[ignore = "remove once part 2 is unlocked"]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), 0);
    }
}
