use std::collections::{BTreeSet, HashMap, HashSet, VecDeque};

use aoc26::read_input;
use regex::Regex;

#[derive(Debug, Eq, PartialEq, Hash)]
enum Desc {
    Loc(i32, i32),
    Relative(i32, i32, String),
    Between(String, String),
    Extend(String, String),
}

fn parse(input: &str) -> Vec<(String, Desc)> {
    let re_isat = Regex::new(r"(\w+) is at (\d+),(\d+)").unwrap();
    let re_relative = Regex::new(r"(\w+) is ([+-]\d+),([+-]\d+) from (\w+)").unwrap();
    let re_between = Regex::new(r"(\w+) is between (\w+) and (\w+)").unwrap();

    let mut res = Vec::new();
    for cap in re_isat.captures_iter(input) {
        res.push((
            cap[1].to_string(),
            Desc::Loc(cap[2].parse().unwrap(), cap[3].parse().unwrap()),
        ));
    }
    for cap in re_relative.captures_iter(input) {
        res.push((
            cap[1].to_string(),
            Desc::Relative(
                cap[2].parse().unwrap(),
                cap[3].parse().unwrap(),
                cap[4].to_string(),
            ),
        ));
    }
    for cap in re_between.captures_iter(input) {
        res.push((
            cap[1].to_string(),
            Desc::Between(cap[2].to_string(), cap[3].to_string()),
        ));
    }
    res
}

fn ops_to_adjacency<'a>(ops: &'a HashMap<String, Desc>) -> HashMap<&'a str, HashSet<&'a str>> {
    let mut res = HashMap::new();

    for (key, desc) in ops.iter() {
        match desc {
            Desc::Loc(_, _) => res.insert(key.as_str(), HashSet::new()),
            Desc::Relative(_, _, other) => {
                res.insert(key.as_str(), HashSet::from([other.as_str()]))
            }
            Desc::Between(a, b) => {
                res.insert(key.as_str(), HashSet::from([a.as_str(), b.as_str()]))
            }
            Desc::Extend(a, b) => res.insert(key.as_str(), HashSet::from([a.as_str(), b.as_str()])),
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
    let ops: HashMap<String, Desc> = parse(input).drain(..).collect();
    let adjacency = ops_to_adjacency(&ops);
    let sorted = topological_sort(&adjacency);

    let mut locations: HashMap<&str, (i32, i32)> = HashMap::new();

    for id in sorted {
        let loc = match ops.get(&id.to_string()).unwrap() {
            Desc::Loc(a, b) => (*a, *b),
            Desc::Relative(a, b, rel) => {
                let src = locations.get(rel.as_str()).unwrap();
                (src.0 + a, src.1 + b)
            }
            Desc::Between(a, b) => {
                let pt1 = locations.get(a.as_str()).unwrap();
                let pt2 = locations.get(b.as_str()).unwrap();
                let xdist = pt2.0 - pt1.0;
                let ydist = pt2.1 - pt1.1;
                (pt1.0 + xdist / 2, pt1.1 + ydist / 2)
            }
            Desc::Extend(a, b) => {
                let pt1 = locations.get(a.as_str()).unwrap();
                let pt2 = locations.get(b.as_str()).unwrap();
                let xdist = pt2.0 - pt1.0;
                let ydist = pt2.1 - pt1.1;
                (pt2.0 + xdist, pt2.1 + ydist)
            }
        };

        if id == "SHOVEL" {
            return loc;
        } else {
            locations.insert(id, loc);
        }
    }

    (0, 0)
}

fn derive_constraints(cons: &mut Vec<(String, Desc)>) {
    let mut new: Vec<(String, Desc)> = Vec::new();

    for (k, desc) in cons.iter() {
        match desc {
            Desc::Relative(x, y, src) => new.push((
                src.to_string(),
                Desc::Relative(-1 * *x, -1 * *y, k.to_string()),
            )),
            Desc::Between(a, b) => {
                new.push((a.to_string(), Desc::Extend(b.to_string(), k.to_string())));
                new.push((b.to_string(), Desc::Extend(a.to_string(), k.to_string())));
            }
            _ => continue,
        }
    }

    cons.append(&mut new);
}

fn dedupe_constraints(cons: &mut Vec<(String, Desc)>) {
    // If points are reached by the same constraint, we only need to keep one
    // ID for it around.
    let mut seen: HashMap<&Desc, &str> = HashMap::new();
    let mut renames: Vec<(String, String)> = Vec::new();

    for (id, con) in cons.iter() {
        // We've seen an ID resulting from this op, reuse it:
        if let Some(existing) = seen.get(con) {
            renames.push((id.to_string(), existing.to_string()));
        } else {
            seen.insert(con, id);
        }
    }

    for (from, to) in renames {
        println!("Renaming {from} to {to}");
        cons.retain(|(id, _)| *id != from);
        for (_, con) in cons.iter_mut() {
            match con {
                Desc::Relative(_, _, a) if *a == from => *a = to.to_string(),
                Desc::Between(a, _) if *a == from => *a = to.to_string(),
                Desc::Between(_, b) if *b == from => *b = to.to_string(),
                Desc::Extend(a, _) if *a == from => *a = to.to_string(),
                Desc::Extend(_, b) if *b == from => *b = to.to_string(),
                _ => continue,
            }
        }
    }
}

fn part2(input: &str) -> (i32, i32) {
    let mut constraints = parse(&input);
    derive_constraints(&mut constraints);
    println!("All Constraints:");
    println!("{:?}", constraints);

    dedupe_constraints(&mut constraints);
    println!("Deduped Constraints:");
    println!("{:?}", constraints);

    let mut unresolved = VecDeque::from(constraints);
    let mut locations: HashMap<String, (i32, i32)> = HashMap::new();

    let mut limiter = 0usize;

    while let Some((id, con)) = unresolved.pop_front() {
        // If we already have a location for this ID, don't bother:
        if locations.contains_key(id.as_str()) {
            continue;
        }

        let loc = match &con {
            Desc::Loc(a, b) => Some((*a, *b)),
            Desc::Relative(a, b, rel) => locations
                .get(rel.as_str())
                .map(|src| (src.0 + a, src.1 + b)),
            Desc::Between(a, b) => locations
                .get(a.as_str())
                .zip(locations.get(b.as_str()))
                .map(|(pt1, pt2)| {
                    let xdist = pt2.0 - pt1.0;
                    let ydist = pt2.1 - pt1.1;
                    (pt1.0 + xdist / 2, pt1.1 + ydist / 2)
                }),
            Desc::Extend(a, b) => locations
                .get(a.as_str())
                .zip(locations.get(b.as_str()))
                .map(|(pt1, pt2)| {
                    let xdist = pt2.0 - pt1.0;
                    let ydist = pt2.1 - pt1.1;
                    (pt2.0 + xdist, pt2.1 + ydist)
                }),
        };

        match loc {
            Some(l) if id == "X" => return l,
            Some(l) => {
                println!("Found location {id}: {l:?}");
                locations.insert(id, l);
            }
            None => unresolved.push_back((id, con)),
        };

        limiter += 1;
        if limiter > 100_000 {
            break;
        }
    }

    println!("Unresolved: {unresolved:?}");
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
