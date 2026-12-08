#[allow(unused_imports)]
use itertools::Itertools;
use std::collections::HashMap;

const DAY: u8 = 7;

enum Pos {
    At(i64,i64),
    From {dx: i64, dy: i64, reference: String },
    Between(String, String),
}

struct Equation {
    terms: HashMap<String, f64>,
    x: f64,
    y: f64,
}

fn to_equation(name: &str, pos: &Pos) -> Equation {
    let mut terms = HashMap::new();
    match pos {
        // "P is at 5,7"  ->  P*1 = 5 (x), 7 (y)
        Pos::At(x, y) => {
            terms.insert(name.to_string(), 1.0);
            Equation { terms, x: *x as f64, y: *y as f64 }
        }
        // "N is 3,4 from R"  ->  N*1 + R*(-1) = 3 (x), 4 (y)
        Pos::From { dx, dy, reference } => {
            terms.insert(name.to_string(), 1.0);
            terms.insert(reference.clone(), -1.0);
            Equation { terms, x: *dx as f64, y: *dy as f64 }
        }
        // "Z is between A and B"  ->  Z*2 + A*(-1) + B*(-1) = 0 (x), 0 (y)
        Pos::Between(a, b) => {
            terms.insert(name.to_string(), 2.0);
            terms.insert(a.clone(), -1.0);
            terms.insert(b.clone(), -1.0);
            Equation { terms, x: 0.0, y: 0.0 }
        }
    }
}

// Change the return types (u64, i64, usize, String...) to whatever the puzzle needs.

fn parse(input: &str) -> Vec<&str> {
    input.lines().collect()
}

fn parse_point(line: &str) -> (String,Pos) {
    let parts: Vec<&str> = line.split_whitespace().collect();
    match parts.as_slice() {
        [name, "is", "at", coords] => {
            let coords: Vec<&str> = coords.split(',').collect();
            let x = coords[0].parse::<i64>().unwrap();
            let y = coords[1].parse::<i64>().unwrap();
            (name.to_string(), Pos::At(x, y))
        }
        [name, "is", "between", a, "and", b] => {
            (name.to_string(), Pos::Between(a.to_string(), b.to_string()))
        }
        [name, "is", coords, "from", reference] => {
            let coords: Vec<&str> = coords.split(',').collect();
            let x = coords[0].parse::<i64>().unwrap();
            let y = coords[1].parse::<i64>().unwrap();
            (name.to_string(), Pos::From { dx: x, dy: y, reference: reference.to_string() })
        }
        _ => {
            panic!("Unrecognized line format: {}", line);
        }
        
    }
}

fn resolve_point(name: &str, points: &HashMap<String, Pos>, visited: &mut HashMap<String, (i64, i64)>) -> (i64, i64) {
    if let Some(&pos) = visited.get(name) {
        return pos;
    }
    let pos = match points.get(name).unwrap_or_else(|| panic!("Point not found: {}", name)) {
        Pos::At(x, y) => (*x, *y),
        Pos::From { dx, dy, reference } => {
            let (rx, ry) = resolve_point(reference, points, visited);
            (rx + dx, ry + dy)
        }
        Pos::Between(a, b) => {
            let (ax, ay) = resolve_point(a, points, visited);
            let (bx, by) = resolve_point(b, points, visited);
            ((ax + bx) / 2, (ay + by) / 2)
        }
    };
    visited.insert(name.to_string(), pos);
    pos
}

// Use `def` (where `point` has multiplier 1) to cancel `point` out of `eq`.
fn substitute(eq: &mut Equation, point: &str, def: &Equation) {
    let Some(k) = eq.terms.get(point).copied() else { return };
    for (other, m) in &def.terms {
        let entry = eq.terms.entry(other.clone()).or_insert(0.0);
        *entry -= k * m;
        if entry.abs() < 1e-9 {
            eq.terms.remove(other);
        }
    }
    eq.x -= k * def.x;
    eq.y -= k * def.y;
}

fn solve(equations: Vec<Equation>) -> HashMap<String, Equation> {
    let mut defs: HashMap<String, Equation> = HashMap::new();
    for mut eq in equations {
        // 1. cancel out every point that already has a definition
        let known: Vec<String> = eq.terms.keys().filter(|p| defs.contains_key(*p)).cloned().collect();
        for p in known {
            substitute(&mut eq, &p, &defs[&p]);
        }
        // 2. nothing left: this equation added no information
        if eq.terms.is_empty() {
            continue;
        }
        // 3. pick the point with the largest multiplier and scale it to 1
        let pivot = eq.terms.iter()
            .max_by(|a, b| a.1.abs().partial_cmp(&b.1.abs()).unwrap())
            .map(|(p, _)| p.clone())
            .unwrap();
        let k = eq.terms[&pivot];
        for m in eq.terms.values_mut() {
            *m /= k;
        }
        eq.x /= k;
        eq.y /= k;
        // 4. cancel the new point out of all older definitions
        for def in defs.values_mut() {
            substitute(def, &pivot, &eq);
        }
        defs.insert(pivot, eq);
    }
    defs
}

fn part1(input: &str) -> (u64,u64) {
    let _data = parse(input);
    let _points: HashMap<String,Pos> = _data.iter().map(|line| parse_point(line)).collect();
    let mut visited = HashMap::new();
    let (x, y) = resolve_point("SHOVEL", &_points, &mut visited);
    (x as u64, y as u64)
}

fn part2(input: &str) -> (u64,u64) {
    let _data = parse(input);
    let _points: Vec<(String, Pos)> = _data.iter().map(|line| parse_point(line)).collect();
    let equations: Vec<Equation> = _points.iter().map(|(name, pos)| to_equation(name, pos)).collect();
    let defs = solve(equations);
    let x = &defs["X"];
    (x.x.round() as u64, x.y.round() as u64)
}

fn main() {
    let input = aoc::read_input(DAY);
    aoc::run("part 1", || format!("{:?}", part1(&input)));
    aoc::run("part 2", || format!("{:?}", part2(&input)));
}

#[cfg(test)]
mod tests {
    use super::*;

    // Paste the example from the puzzle text between the quotes.
    // The backslash after the opening quote skips the first newline.
    const EXAMPLE: &str = "\
A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B
";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), (10185,13797));
    }

    #[test]
    #[ignore = "remove once part 2 is unlocked"]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), (0,0));
    }
}
