use std::collections::{HashMap, HashSet};

use aoc26::read_input;

fn parse(input: &str) -> HashMap<u32, HashSet<u32>> {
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
    graph
}

fn part1(input: &str) -> u32 {
    let mut graph = parse(input);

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

enum Dir {
    Up,
    Down,
    Left,
    Right,
}

impl Dir {
    fn next(&self) -> Dir {
        // Clockwise
        match self {
            Dir::Up => Dir::Right,
            Dir::Right => Dir::Down,
            Dir::Down => Dir::Left,
            Dir::Left => Dir::Up,
        }
    }

    fn step(&self, coord: (i32, i32)) -> (i32, i32) {
        match &self {
            Dir::Up => (coord.0 - 1, coord.1),
            Dir::Right => (coord.0, coord.1 + 1),
            Dir::Down => (coord.0 + 1, coord.1),
            Dir::Left => (coord.0, coord.1 - 1),
        }
    }
}

fn part2(
    input: &str,
    coord_1: (i32, i32),
    coord_2: (i32, i32),
    coord_3: (i32, i32),
    target_id: u32,
) -> (i32, i32) {
    let mut graph = parse(input);

    // Build a relative coordinate map based on connections.
    // Everything is relative to the first corner we find.
    let area = graph.len();
    let mut map: HashMap<u32, (i32, i32)> = HashMap::with_capacity(area);

    // Start at a corner:
    let mut curr_coord = (0, 0);
    let mut curr_direction = Dir::Right;
    let mut curr_id = graph
        .iter()
        .filter_map(|(id, v)| match v.len() {
            2 => Some(*id),
            _ => None,
        })
        .next()
        .unwrap();
    map.insert(curr_id, curr_coord);

    println!("Picked: {:?}", curr_id);
    println!("Placing at: {:?}", curr_coord);
    println!("---");

    let mut candidates = graph.remove(&curr_id).unwrap();
    for conns in graph.values_mut() {
        conns.remove(&curr_id);
    }

    while map.len() < area {
        // Pick from the connections on the current point, with least amount of connections
        curr_id = candidates
            .iter()
            .map(|id| (*id, graph.get(id).unwrap().len()))
            .min_by_key(|(_id, len)| *len)
            .unwrap()
            .0;

        curr_coord = curr_direction.step(curr_coord);
        println!("Candidates: {:?}", candidates);
        println!("Picked: {:?}", curr_id);
        println!("Placing at: {:?}", curr_coord);

        map.insert(curr_id, curr_coord);

        candidates = graph.remove(&curr_id).unwrap();

        // If the current point had only 1 connection left, we're at a corner
        // meaning we switch direction:
        if candidates.len() == 1 {
            println!("> Was a corner, so switching direction.");
            curr_direction = curr_direction.next();
        }

        for conns in graph.values_mut() {
            conns.remove(&curr_id);
        }
        println!("---");
    }

    println!("{:?}", map);

    // Now construct the transformations to get the points at the given coordinates
    // Let's calculate the distance from each point to its target.
    // This will reveal whether this is just a translation or also rotation or flipping:
    let p1 = map.get(&1).unwrap();
    let p2 = map.get(&2).unwrap();
    let p3 = map.get(&3).unwrap();

    let d1 = (p1.0 - coord_1.0, p1.1 - coord_1.1);
    let d2 = (p2.0 - coord_2.0, p2.1 - coord_2.1);
    let d3 = (p3.0 - coord_3.0, p3.1 - coord_3.1);
    println!("d1: {:?} | d2: {:?} | d3: {:?}", d1, d2, d3);

    let target_orig = map.get(&target_id).unwrap();

    (target_orig.0 - d1.0, target_orig.1 - d1.1)
}

fn main() {
    let input = read_input(6);
    println!("part 1: {}", part1(&input));
    println!(
        "part 2: {:?}",
        part2(&input, (47, 30), (29, 59), (56, 35), 2026)
    );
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
        assert_eq!(part2(EXAMPLE, (11, 20), (10, 22), (12, 20), 7), (12, 22));
    }
}
