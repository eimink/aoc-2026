#[allow(unused_imports)]
use itertools::Itertools;
use std::cmp::Reverse;

const DAY: u8 = 2;

const WAYPOINTS: [&str; 6] = ["r", "o", "y", "g", "b", "v"];

// Change the return types (u64, i64, usize, String...) to whatever the puzzle needs.

fn parse(input: &str) -> Vec<&str> {
    input.lines().collect()
}

fn calc_route(route: &str) -> u64 {
    let mut total_distance = 0;
    for (index, waypoint) in route.chars().enumerate() {
        if index + 1 >= route.chars().count() {
            break;
        }
        let from = WAYPOINTS.iter().position(|&w| w == waypoint.to_string()).unwrap();
        let to = WAYPOINTS.iter().position(|&w| w == route.chars().nth(index + 1).unwrap().to_string()).unwrap();

        let d = (to + WAYPOINTS.len() - from) % WAYPOINTS.len();
        let d2 = if d == 0 {
            WAYPOINTS.len()
        } else {
            d
        };
        total_distance += d2;
    }
    total_distance as u64
}

fn part1(input: &str) -> u64 {
    let _data = parse(input);
    let route = "r".to_string() + _data[0];
    calc_route(&route)
}

fn part2(input: &str) -> u64 {
    let _data = parse(input);
    let mut route: Vec<char> = format!("r{}", _data[0]).chars().collect();
    
    route.sort_by_key(|point| {
        let index = WAYPOINTS.iter().position(|w| w.starts_with(*point)).unwrap();
        Reverse(if index == 0 { WAYPOINTS.len() } else { index })
    });
    let route: String = route.into_iter().collect();
    calc_route(&route)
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
obbvb
";
    const EXAMPLE2: &str = "\
vrvbvg
";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), 16);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE2), 33);
    }
}
