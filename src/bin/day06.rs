#[allow(unused_imports)]
use itertools::Itertools;
use std::collections::{BTreeMap, BTreeSet};

const DAY: u8 = 6;

type Graph = BTreeMap<u32, BTreeSet<u32>>;
type P = (i64, i64);

// Change the return types (u64, i64, usize, String...) to whatever the puzzle needs.

fn parse(input: &str) -> Result<Graph, String> {
    let mut g = Graph::new();
    for (i, line) in input.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let err = |m: &str| format!("line {}: {m}: {line:?}", i + 1);
        let (from, rest) = line.split_once('-').ok_or_else(|| err("missing '-'"))?;
        let from: u32 = from.trim().parse().map_err(|_| err("bad node"))?;
        g.entry(from).or_default();
        for to in rest.split(',') {
            let to: u32 = to.trim().parse().map_err(|_| err("bad neighbour"))?;
            g.entry(from).or_default().insert(to);
            g.entry(to).or_default().insert(from);
        }
    }
    Ok(g)
}

fn eccentricity(g: &Graph, start: u32) -> Option<usize> {
    let mut dist = BTreeMap::from([(start, 0usize)]);
    let mut q = std::collections::VecDeque::from([start]);
    while let Some(n) = q.pop_front() {
        let d = dist[&n];
        for &m in &g[&n] {
            if !dist.contains_key(&m) {
                dist.insert(m, d + 1);
                q.push_back(m);
            }
        }
    }
    // None if the graph is disconnected: center is undefined
    (dist.len() == g.len()).then(|| *dist.values().max().unwrap())
}

fn eccentricities(g: &Graph) -> Vec<(u32, usize)> {
    g.keys().filter_map(|&n| eccentricity(g, n).map(|e| (n, e))).collect()
}

fn center(g: &Graph) -> Vec<u32> {
    let ecc = eccentricities(g);
    let min = ecc.iter().map(|&(_, e)| e).min();
    ecc.iter().filter(|&&(_, e)| Some(e) == min).map(|&(n, _)| n).collect()
}

// ---------- part 2: unfold onto a grid, then orient by three anchors ----------

fn sub(a: P, b: P) -> P {
    (a.0 - b.0, a.1 - b.1)
}

fn add(a: P, b: P) -> P {
    (a.0 + b.0, a.1 + b.1)
}

/// All 4-cycles in cycle order, canonicalised. In a unit grid every 4-cycle is one square.
fn squares(g: &Graph) -> Vec<[u32; 4]> {
    let mut out = BTreeSet::new();
    for (&a, na) in g {
        for &b in na {
            for &c in &g[&b] {
                if c == a {
                    continue;
                }
                for &d in &g[&c] {
                    if d != a && d != b && na.contains(&d) {
                        let mut s = [a, b, c, d];
                        let m = (0..4).min_by_key(|&i| s[i]).unwrap();
                        s.rotate_left(m);
                        if s[1] > s[3] {
                            s.swap(1, 3);
                        }
                        out.insert(s);
                    }
                }
            }
        }
    }
    out.into_iter().collect()
}

/// Integer grid coordinates for every light (unit spacing, arbitrary orientation).
fn unfold(g: &Graph) -> Result<BTreeMap<u32, P>, String> {
    let sqs = squares(g);
    let first = sqs.first().ok_or("no squares in graph")?;
    let mut pos: BTreeMap<u32, P> = first.iter().copied().zip([(0, 0), (1, 0), (1, 1), (0, 1)]).collect();
    let mut done = vec![false; sqs.len()];
    done[0] = true;

    let mut changed = true;
    while changed {
        changed = false;
        for si in 0..sqs.len() {
            if done[si] {
                continue;
            }
            let s = sqs[si];
            let at = |i: usize| s[i % 4];
            let placed: Vec<usize> = (0..4).filter(|&i| pos.contains_key(&s[i])).collect();
            match placed.len() {
                4 => {}
                3 => {
                    // missing corner = its two neighbours minus the opposite corner
                    let m = (0..4).find(|i| !placed.contains(i)).unwrap();
                    let p = sub(add(pos[&at(m + 1)], pos[&at(m + 3)]), pos[&at(m + 2)]);
                    pos.insert(at(m), p);
                }
                2 => {
                    let (i, j) = (placed[0], placed[1]);
                    let i = match (j + 4 - i) % 4 {
                        1 => i,
                        3 => j,
                        _ => continue, // diagonal pair: wait for more info
                    };
                    let (a, b) = (at(i), at(i + 1));
                    // a done square owning edge a-b: its other neighbour of a tells us which side is taken
                    let owner = sqs.iter().zip(&done).find_map(|(t, &d)| {
                        if !d {
                            return None;
                        }
                        let k = t.iter().position(|&x| x == a)?;
                        let (l, r) = (t[(k + 3) % 4], t[(k + 1) % 4]);
                        if r == b {
                            Some(l)
                        } else if l == b {
                            Some(r)
                        } else {
                            None
                        }
                    });
                    let Some(e) = owner else { continue };
                    let o = sub(pos[&e], pos[&a]);
                    pos.insert(at(i + 3), sub(pos[&a], o));
                    pos.insert(at(i + 2), sub(pos[&b], o));
                }
                _ => continue,
            }
            done[si] = true;
            changed = true;
        }
    }

    let missing: Vec<_> = g.keys().filter(|n| !pos.contains_key(n)).collect();
    if !missing.is_empty() {
        return Err(format!("could not place: {missing:?}"));
    }
    for (a, ns) in g {
        for b in ns {
            let d = sub(pos[a], pos[b]);
            if d.0.abs() + d.1.abs() != 1 {
                return Err(format!("edge {a}-{b} is not unit length"));
            }
        }
    }
    if pos.values().collect::<BTreeSet<_>>().len() != pos.len() {
        return Err("two lights unfolded onto the same spot".into());
    }
    Ok(pos)
}

/// Where light `id` lands, given three anchor lights. Exact integer affine map:
/// q = q1 + Pm * adj(G) * (g - g1) / det(G)
fn locate(input: &str, anchors: [(u32, P); 3], id: u32) -> Result<P, String> {
    let pos = unfold(&parse(input)?)?;
    let get = |n: u32| pos.get(&n).copied().ok_or(format!("no light {n}"));
    let (g1, g2, g3) = (get(anchors[0].0)?, get(anchors[1].0)?, get(anchors[2].0)?);
    let (q1, q2, q3) = (anchors[0].1, anchors[1].1, anchors[2].1);
    let (u, v) = (sub(g2, g1), sub(g3, g1));
    let (pu, pv) = (sub(q2, q1), sub(q3, q1));
    let det = u.0 * v.1 - u.1 * v.0;
    if det == 0 {
        return Err("anchor lights are collinear".into());
    }
    let d = sub(get(id)?, g1);
    let (a, b) = (v.1 * d.0 - v.0 * d.1, u.0 * d.1 - u.1 * d.0);
    let (x, y) = (pu.0 * a + pv.0 * b, pu.1 * a + pv.1 * b);
    if x % det != 0 || y % det != 0 {
        return Err(format!("light {id} lands off-integer; anchors don't fit a rotated/flipped grid"));
    }
    Ok((q1.0 + x / det, q1.1 + y / det))
}

fn part1(input: &str) -> u64 {
    let _data = parse(input);
    let g = _data.unwrap_or_else(|e| panic!("{e}"));
    center(&g).first().copied().unwrap_or(0) as u64
}

fn part2(input: &str, anchors: [(u32, P); 3], id: u32) -> String {
    let (x, y) = locate(input, anchors, id).unwrap_or_else(|e| panic!("{e}"));
    format!("{x},{y}")
}

fn main() {
    let input = aoc::read_input(DAY);
    aoc::run("part 1", || part1(&input));
    let anchors = [(1, (47, 30)), (2, (29, 59)), (3, (56, 35))];
    aoc::run("part 2", || part2(&input, anchors, 2026));
}

#[cfg(test)]
mod tests {
    use super::*;

    // Paste the example from the puzzle text between the quotes.
    // The backslash after the opening quote skips the first newline.
    const EXAMPLE: &str = "\
7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3
";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), 6);
    }

    #[test]
    fn part2_example() {
        // the example uses its own anchors and asks about light 7
        let anchors = [(1, (11, 20)), (2, (10, 22)), (3, (12, 20))];
        assert_eq!(part2(EXAMPLE, anchors, 7), "12,22");
    }
}