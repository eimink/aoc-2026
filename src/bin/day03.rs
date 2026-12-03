#[allow(unused_imports)]
use itertools::Itertools;

const DAY: u8 = 3;

// Change the return types (u64, i64, usize, String...) to whatever the puzzle needs.

fn parse(input: &str) -> Vec<&str> {
    input.lines().collect()
}

fn part1(input: &str) -> u64 {
    let _data = parse(input);
    let h = _data.len();
    let w = _data[0].len();
    let mut count = 0;
    for r in 0 .. h-1 {
        let row = _data[r].as_bytes();
        for c in 0 .. w-1 {
            if row[c] != b'#' { continue }
            for c2 in (c+1) .. w {
                if row[c2] != b'#' { continue }
                let d = c2 - c;
                if r + d >= h { break }
                let b = _data[r + d].as_bytes();
                if b[c] == b'#' && b[c2] == b'#' { count += 1; }
            }
        }
    }
    count
}

fn part2(input: &str) -> u64 {
    let _data = parse(input);
    let h = _data.len();
    let w = _data[0].len();
    let mut count = 0;
    let at = |r: isize, c: isize| -> bool {
        r >= 0 && c >= 0 && (r as usize) < h && (c as usize) < w && _data[r as usize].as_bytes()[c as usize] == b'#'
    };
    let mut points: Vec<(isize, isize)> = Vec::new();
    for r in 0..h {
        for c in 0..w {
            if at(r as isize, c as isize) {
                points.push((r as isize, c as isize));
            }
        }
    }
    for &(r1, c1) in &points {
        for &(r2, c2) in &points {
            if (r1, c1) == (r2, c2) {
                continue;
            }
            let dr = r2 - r1;
            let dc = c2 - c1;
            // edge (r1,c1) -> (r2,c2); rotate it 90° to place the other two corners
            if at(r2 - dc, c2 + dr) && at(r1 - dc, c1 + dr) {
                count += 1;
            }
        }
    }
    count / 4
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
#.#.#
.....
#.#.#
.....
#.#.#
";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), 5);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), 6);
    }
}
