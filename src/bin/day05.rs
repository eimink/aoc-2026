#[allow(unused_imports)]
use itertools::Itertools;
use std::collections::HashSet;

const DAY: u8 = 5;

#[derive(Debug)]
enum Operand {
    Add,
    Multiply,
    Divide,
    Replace,
    Octal,
    Backspace,
}

#[derive(Debug)]
struct Button {
    n1: u8,
    n2: u8,
    action: Operand,
}

// Change the return types (u64, i64, usize, String...) to whatever the puzzle needs.

fn parse(input: &str) -> Vec<&str> {
    input.lines().collect()
}

fn parse_buttons(line: &str) -> Vec<Button> {
    line.split_whitespace().map(|text| parse_button(text)).collect()
}

fn parse_button(text: &str) -> Button {
    let inner = text.strip_prefix('[').unwrap().strip_suffix(']').unwrap();
    if inner.chars().count() == 1 {
            let n1 = inner.parse::<u8>().unwrap();
            let n2 = 0;
            let action = Operand::Add;
            return Button { n1, n2, action };
        }
    else if inner.chars().nth(0) == Some('*') {
        let n1 = inner.chars().nth(1).unwrap().to_digit(10).unwrap() as u8;
        let n2 = 0;
        let action = Operand::Multiply;
        return Button { n1, n2, action};
    }
    else if inner.chars().nth(0) == Some('/') {
        let n1 = inner.chars().nth(1).unwrap().to_digit(10).unwrap() as u8;
        let n2 = 0;
        let action = Operand::Divide;
        return Button { n1, n2, action };
    }
    else {
        if inner.chars().nth(1) == Some('-') {
            let n1 = inner.chars().nth(0).unwrap().to_digit(10).unwrap() as u8;
            let n2 = inner.chars().nth(3).unwrap().to_digit(10).unwrap() as u8;
            let action = Operand::Replace;
            return Button { n1, n2, action };
        }
        else if inner == "oct" {
            let n1 = 0;
            let n2 = 0;
            let action = Operand::Octal;
            return Button { n1, n2, action };
        }
        else if inner == "bksp" {
            let n1 = 0;
            let n2 = 0;
            let action = Operand::Backspace;
            return Button { n1, n2, action };
        }
        else {
            panic!("Unknown button format: {}", inner);
        }
    }
}

fn execute_button(start: u64, button: &Button) -> u64 {
    let old = start;
    let new = match button.action {
        Operand::Add => if start == 0 { button.n1 as u64 } else { start * 10 + button.n1 as u64 },
        Operand::Multiply => start * button.n1 as u64,
        Operand::Divide => start / button.n1 as u64,
        Operand::Replace => start.to_string().replace(&button.n1.to_string(), &button.n2.to_string()).parse::<u64>().unwrap(),
        Operand::Octal => format!("{start:o}").parse::<u64>().unwrap(),
        Operand::Backspace => start / 10,
    };
    if new > 9999  { return old; }
    new
}

fn execute_sequence(sequence: &[&Button]) -> u64 {
    sequence.iter().fold(0, |acc, button| execute_button(acc, button))
}

fn part1(input: &str) -> u64 {
    let _data = parse(input);
    let buttons = parse_buttons(_data[0]);
    let btn_permut: Vec<Vec<&Button>> = (0..=3)
        .flat_map(|len| {
            std::iter::repeat(buttons.iter())
                .take(len)
                .multi_cartesian_product()
        })
        .collect();
    let results = btn_permut.iter()
        .map(|seq| execute_sequence(seq))
        .unique()
        .collect::<Vec<u64>>();
    results.iter().sum::<u64>()
}

fn explore(value: u64, sequence: &[&Button], seen: &mut HashSet<u64>) {
    if seen.contains(&value) {
        return;
    }
    seen.insert(value);
    for &button in sequence {
        let new_value = execute_button(value, button);
        explore(new_value, sequence, seen);
    }
}

fn part2(input: &str) -> u64 {
    let _data = parse(input);
    let buttons = parse_buttons(_data[0]);
    let mut seen = HashSet::new();
    explore(0, &buttons.iter().collect::<Vec<&Button>>(), &mut seen);
    seen.iter().sum::<u64>()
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
[9] [*9] [/2] [1->9] [oct] [bksp]
";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), 4268);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), 35332647);
    }
}
