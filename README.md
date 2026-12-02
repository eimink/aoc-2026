# Advent of Code — Rust

Refreshing my memory about Rust and it's syntax while trying to have fun. Claude and other agents have been assigned the role of a tutor for this one.

## Daily loop

```sh
./new-day.sh 1                     # creates src/bin/day01.rs, fetches input/01.txt
cargo test --bin day01             # paste the puzzle example into EXAMPLE first
cargo run --release --bin day01    # real input, prints answers + timings
cargo clippy --bin day01           # idiomatic-Rust feedback
```

Input fetching needs your session cookie: log in at adventofcode.com, copy the
`session` cookie value from browser dev tools, and save it to `.session`
(gitignored). Without it, paste the input into `input/DD.txt` by hand.

Part 2 test starts `#[ignore]`d; delete that line once part 2 unlocks.

## Learning aids

- `CLAUDE.md` puts Claude in tutor mode for this folder: hints over answers,
  compiler errors explained by concept, a code review after each day.
- `rustup doc --std` opens the standard library docs offline.
  `rustup doc --book` opens The Rust Programming Language.
- Rust by Example: https://doc.rust-lang.org/rust-by-example/
- itertools docs: https://docs.rs/itertools

## Concepts AoC tends to exercise

| Puzzle shape            | Rust to reach for                                         |
|-------------------------|-----------------------------------------------------------|
| Lines of numbers        | `lines()`, `split_whitespace()`, `parse::<i64>()`, `?`    |
| Structured records      | `struct` + `impl FromStr`, `split_once`                   |
| Instructions / commands | `enum` + `match`                                          |
| 2D grids                | `Vec<Vec<u8>>` or flat `Vec` + width, `as_bytes()`        |
| Counting / lookup       | `HashMap`, `HashSet`, `entry().or_insert(0)`              |
| BFS / shortest path     | `VecDeque`, `BinaryHeap` with `Reverse`                   |
| Pairs / windows         | `windows(2)`, `zip`, `itertools::tuple_combinations`      |
| Memoised recursion      | `HashMap` cache passed as `&mut`                          |
