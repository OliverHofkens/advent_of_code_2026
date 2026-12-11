use std::collections::{HashMap, HashSet};

use aoc26::read_input;

fn part1(input: &str) -> u32 {
    let mut graph: HashMap<u32, HashSet<u32>> = HashMap::new();

    for line in input.lines() {
        let (id, conns) = line.split_once('-').unwrap();
        graph.insert(
            id.parse().unwrap(),
            conns.split(',').map(|c| c.parse().unwrap()).collect(),
        );
    }

    // Make the graph complete, i.e. ensure all connections are listed
    for (id, conns) in graph.clone() {
        for conn in conns {
            graph
                .entry(conn)
                .and_modify(|edges| {
                    edges.insert(id);
                })
                .or_insert(HashSet::from([id]));
        }
    }

    // Calculate the edge of the graph, i.e. everything with less than 4 connections,
    // then remove them. Repeat until 1 item is left: the center.
    while graph.len() > 1 {
        let edge: Vec<u32> = graph
            .iter()
            .filter_map(|(id, v)| match v.len() {
                a if a < 4 => Some(*id),
                _ => None,
            })
            .collect();

        for id in edge {
            graph.remove(&id);
            for conns in graph.values_mut() {
                conns.remove(&id);
            }
        }
    }

    *graph.keys().next().unwrap()
}

fn part2(input: &str) -> u64 {
    0
}

fn main() {
    let input = read_input(6);
    println!("part 1: {}", part1(&input));
    println!("part 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = include_str!("../../examples/day06.txt");

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), 6);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), 0);
    }
}
