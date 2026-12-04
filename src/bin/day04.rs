#[allow(unused_imports)]
use itertools::Itertools;

const DAY: u8 = 4;

// Change the return types (u64, i64, usize, String...) to whatever the puzzle needs.

fn parse(input: &str) -> Vec<&str> {
    input.lines().collect()
}

fn shortest(line: &str) -> u64 {
    let n = line.len();
    for p in 1..n {
        if fits(line, p) {
            return p as u64;
        }
    }
    n as u64
}

fn fits(line: &str, pos: usize) -> bool {
    let mut s = vec![0u8; pos];
    for i in 0..(line.len()) {
        let c = line.as_bytes()[i];
        if c == b'?' {
            continue;
        }
        let slot = i % pos;
        if s[slot] == 0 {
            s[slot] = c;
        } else if s[slot] != c {
            return false;
        }
    }
    true
}

fn part1(input: &str) -> u64 {
    let _data = parse(input);
    _data.iter().map(|line| shortest(line)).sum()
}

fn part2(input: &str) -> u64 {
    let _data = parse(input);
    shortest(&_data.concat())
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
rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???
";
    const EXAMPLE2: &str = "\
rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r
";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), 16);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE2), 16);
    }
}
