pub mod collections;

use std::fs;

pub fn read_input(day: u8) -> String {
    let path = format!("inputs/day{day:02}.txt");
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("cannot read {path}: {e}"))
}
