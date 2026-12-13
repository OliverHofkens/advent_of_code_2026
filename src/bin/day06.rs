use std::collections::{HashMap, HashSet, VecDeque};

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

fn manhattan_dist(graph: &HashMap<u32, HashSet<u32>>, a: u32, b: u32) -> usize {
    if a == b {
        return 0;
    }
    // BFS with distance tracking
    let mut conns: VecDeque<(u32, usize)> = VecDeque::from([(a, 0)]);
    let mut seen: HashSet<u32> = HashSet::new();

    while let Some((id, dist)) = conns.pop_front() {
        // Find the neighbors and if not the target point,
        // add them to queue with distance + 1.
        let next_dist = dist + 1;
        for conn in graph.get(&id).unwrap() {
            if *conn == b {
                return next_dist;
            } else if !seen.contains(conn) {
                conns.push_back((*conn, next_dist));
                seen.insert(*conn);
            }
        }
    }
    0
}

fn derive_coord(
    graph: &HashMap<u32, HashSet<u32>>,
    corners: &[(u32, (usize, usize))],
    pt: u32,
) -> (i32, i32) {
    let (c1id, _c1) = corners[0];
    let (c2id, _c2) = corners[1];
    // Dist from corners:
    let d1 = manhattan_dist(graph, c1id, pt);
    let d2 = manhattan_dist(graph, c2id, pt);
    println!("Pt {pt} is {d1} away from {c1id} and {d2} away from {c2id}");
    // Algebra time!
    // d1 = r + c
    // d2 = r + (H - c)
    // Add together to eliminate and we get:
    let side_len = graph.len().isqrt() - 1;
    let row = (d1 + d2 - side_len) / 2;
    let col = d1 - row;

    (row as i32, col as i32)
}

fn translation(c1: (i32, i32), c2: (i32, i32)) -> (i32, i32) {
    (c1.0 - c2.0, c1.1 - c2.1)
}

fn swap(pt: (i32, i32)) -> (i32, i32) {
    (pt.1, pt.0)
}

fn neg_first(pt: (i32, i32)) -> (i32, i32) {
    (-pt.0, pt.1)
}

fn neg_second(pt: (i32, i32)) -> (i32, i32) {
    (pt.0, -pt.1)
}

fn part2(
    input: &str,
    coord_1: (i32, i32),
    coord_2: (i32, i32),
    coord_3: (i32, i32),
    target_id: u32,
) -> (i32, i32) {
    let graph = parse(input);

    // Build a relative coordinate map based on connections.
    let area = graph.len();
    let side_len = area.isqrt() - 1;
    let mut corners: Vec<(u32, (usize, usize))> = Vec::new();

    // Find the corners and assign them coordinates:
    let corner_ids: Vec<u32> = graph
        .iter()
        .filter_map(|(id, v)| match v.len() {
            2 => Some(*id),
            _ => None,
        })
        .collect();

    corners.push((corner_ids[0], (0, 0)));

    // Find a second corner on the same axis:
    for c in &corner_ids[1..] {
        if manhattan_dist(&graph, corners[0].0, *c) == side_len {
            corners.push((*c, (0, side_len)));
            break;
        }
    }

    // Derive coordinates for the given points 1, 2, and 3:
    let mut p1 = derive_coord(&graph, &corners, 1);
    let mut p2 = derive_coord(&graph, &corners, 2);
    let mut p3 = derive_coord(&graph, &corners, 3);
    let mut target_orig = derive_coord(&graph, &corners, target_id);

    println!("Corners: {:?}", corners);
    println!("Coords: 1: {:?}, 2: {:?}, 3: {:?}", p1, p2, p3);

    // We want to find a rotation/reflection of our original coordinate system
    // that results in a plain translation of points, i.e. d1 == d2 == d3
    for do_swap in [false, true] {
        if do_swap {
            p1 = swap(p1);
            p2 = swap(p2);
            p3 = swap(p3);
            target_orig = swap(target_orig);
        }

        for do_neg_first in [false, true] {
            if do_neg_first {
                p1 = neg_first(p1);
                p2 = neg_first(p2);
                p3 = neg_first(p3);
                target_orig = neg_first(target_orig);
            }

            for do_neg_second in [false, true] {
                if do_neg_second {
                    p1 = neg_second(p1);
                    p2 = neg_second(p2);
                    p3 = neg_second(p3);
                    target_orig = neg_second(target_orig);
                }

                let d1 = translation(p1, coord_1);
                let d2 = translation(p2, coord_2);
                let d3 = translation(p3, coord_3);
                println!("d1: {:?} | d2: {:?} | d3: {:?}", d1, d2, d3);

                if d1 == d2 && d2 == d3 {
                    println!("Found it! D1: {:?}, D2: {:?}, D3: {:?}", d1, d2, d3);
                    return (target_orig.0 - d1.0, target_orig.1 - d1.1);
                }
            }
        }
    }

    (0, 0)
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
