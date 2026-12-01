//! Shared helpers for every day. Add your own here as patterns repeat
//! (grid parsing, neighbours, etc.) — writing them is part of the learning.

use std::fmt::Display;
use std::time::Instant;

/// Reads `input/DD.txt` from the project root.
pub fn read_input(day: u8) -> String {
    let path = format!("{}/input/{day:02}.txt", env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("cannot read {path}: {e}\nrun ./new-day.sh {day} or paste your input there"))
}

/// Runs one part, printing the answer and how long it took.
pub fn run<T: Display>(label: &str, f: impl FnOnce() -> T) {
    let start = Instant::now();
    let answer = f();
    println!("{label}: {answer}  ({:.2?})", start.elapsed());
}
