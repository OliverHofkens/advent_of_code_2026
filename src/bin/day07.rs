use std::collections::{BTreeSet, HashMap, HashSet};

use aoc26::read_input;
use regex::Regex;

#[derive(Debug)]
enum Desc {
    Loc(String, i32, i32),
    Relative(String, i32, i32, String),
    Between(String, String, String),
}

fn parse(input: &str) -> HashMap<String, Desc> {
    let re_isat = Regex::new(r"(\w+) is at (\d+),(\d+)").unwrap();
    let re_relative = Regex::new(r"(\w+) is ([+-]\d+),([+-]\d+) from (\w+)").unwrap();
    let re_between = Regex::new(r"(\w+) is between (\w+) and (\w+)").unwrap();

    let mut res = HashMap::new();
    for cap in re_isat.captures_iter(input) {
        res.insert(
            cap[1].to_string(),
            Desc::Loc(
                cap[1].to_string(),
                cap[2].parse().unwrap(),
                cap[3].parse().unwrap(),
            ),
        );
    }
    for cap in re_relative.captures_iter(input) {
        res.insert(
            cap[1].to_string(),
            Desc::Relative(
                cap[1].to_string(),
                cap[2].parse().unwrap(),
                cap[3].parse().unwrap(),
                cap[4].to_string(),
            ),
        );
    }
    for cap in re_between.captures_iter(input) {
        res.insert(
            cap[1].to_string(),
            Desc::Between(cap[1].to_string(), cap[2].to_string(), cap[3].to_string()),
        );
    }
    res
}

fn ops_to_adjacency<'a>(ops: &'a HashMap<String, Desc>) -> HashMap<&'a str, HashSet<&'a str>> {
    let mut res = HashMap::new();

    for (key, desc) in ops.iter() {
        match desc {
            Desc::Loc(_, _, _) => res.insert(key.as_str(), HashSet::new()),
            Desc::Relative(_, _, _, other) => {
                res.insert(key.as_str(), HashSet::from([other.as_str()]))
            }
            Desc::Between(_, a, b) => {
                res.insert(key.as_str(), HashSet::from([a.as_str(), b.as_str()]))
            }
        };
    }

    res
}

fn topological_sort<'a>(adj: &HashMap<&'a str, HashSet<&str>>) -> Vec<&'a str> {
    let mut scratch = adj.clone();
    let mut sorted: Vec<&str> = Vec::new();
    let mut no_inc: BTreeSet<&str> = scratch
        .iter()
        .filter_map(|(k, v)| if v.is_empty() { Some(*k) } else { None })
        .collect();

    while let Some(vertex) = no_inc.pop_first() {
        sorted.push(vertex);
        scratch.remove(vertex);

        for (k, v) in scratch.iter_mut() {
            if v.remove(vertex) && v.is_empty() {
                no_inc.insert(*k);
            }
        }
    }

    if !scratch.is_empty() {
        // There are unknowns and cycles in the input on purpose.
        // panic!("Cycle detected! {:?}", scratch);
    }

    sorted
}

fn part1(input: &str) -> (i32, i32) {
    let ops = parse(input);
    println!("{:?}", ops);
    let adjacency = ops_to_adjacency(&ops);
    println!("{:?}", adjacency);
    let sorted = topological_sort(&adjacency);
    println!("{:?}", sorted);

    let mut locations: HashMap<&str, (i32, i32)> = HashMap::new();

    for id in sorted {
        let loc = match ops.get(&id.to_string()).unwrap() {
            Desc::Loc(_, a, b) => (*a, *b),
            Desc::Relative(_, a, b, rel) => {
                let src = locations.get(rel.as_str()).unwrap();
                (src.0 + a, src.1 + b)
            }
            Desc::Between(_, a, b) => {
                let pt1 = locations.get(a.as_str()).unwrap();
                let pt2 = locations.get(b.as_str()).unwrap();
                let xdist = pt2.0 - pt1.0;
                let ydist = pt2.1 - pt1.1;
                (pt1.0 + xdist / 2, pt1.1 + ydist / 2)
            }
        };

        if id == "SHOVEL" {
            println!("Locations: {:?}", locations);
            return loc;
        } else {
            locations.insert(id, loc);
        }
    }

    (0, 0)
}

fn part2(input: &str) -> (i32, i32) {
    (0, 0)
}

fn main() {
    let input = read_input(7);
    println!("part 1: {:?}", part1(&input));
    println!("part 2: {:?}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = include_str!("../../examples/day07.txt");

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), (10185, 13797));
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), (0, 0));
    }
}
