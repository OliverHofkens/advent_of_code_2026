use aoc26::{collections::MultiSet, read_input};

const WAYPOINTS: &str = "roygbv";

fn part1(input: &str) -> usize {
    let mut state = WAYPOINTS.chars().cycle().enumerate();

    // Start at Red:
    state.next();

    for nxt in input.chars() {
        if !WAYPOINTS.contains(nxt) {
            continue;
        }
        state.find(|(_dist, wp)| *wp == nxt);
    }

    state.next().unwrap().0 - 1
}

fn part2(input: &str) -> usize {
    let mut ms: MultiSet<char> = MultiSet::new();

    // Count how often each waypoint appears
    for nxt in input.chars() {
        if !WAYPOINTS.contains(nxt) {
            continue;
        }
        ms.add(nxt);
    }

    let mut result: usize = 0;
    let mut curr = 'r';

    // We start at Red, so next reds are best move, and add +6:
    result += ms.count(&'r') * WAYPOINTS.len();

    // Then, the optimal move is always to go to the furthest letter (5 away)
    // and visiting all of that letter:
    for nxt in WAYPOINTS.chars().rev() {
        if nxt == 'r' {
            break;
        }
        let count = ms.count(&nxt);
        if count > 0 {
            result += dist(&curr, &nxt);
            result += (ms.count(&nxt) - 1) * WAYPOINTS.len();
            curr = nxt;
        }
    }

    result
}

fn dist(start: &char, end: &char) -> usize {
    let start_idx = WAYPOINTS.chars().position(|c| c == *start).unwrap();
    let end_idx = WAYPOINTS.chars().position(|c| c == *end).unwrap();

    if start_idx == end_idx {
        WAYPOINTS.len()
    } else if start_idx > end_idx {
        // Wrap around
        WAYPOINTS.len() - (start_idx - end_idx)
    } else {
        end_idx - start_idx
    }
}

fn main() {
    let input = read_input(2);
    println!("part 1: {}", part1(&input));
    println!("part 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dist_non_wrapping() {
        assert_eq!(dist(&'r', &'o'), 1);
        assert_eq!(dist(&'r', &'y'), 2);
        assert_eq!(dist(&'y', &'v'), 3);
    }

    #[test]
    fn dist_wrapping() {
        assert_eq!(dist(&'r', &'r'), 6);
        assert_eq!(dist(&'v', &'r'), 1);
        assert_eq!(dist(&'b', &'g'), 5);
    }

    #[test]
    fn part1_examples() {
        assert_eq!(part1("obbvb"), 16);
        assert_eq!(part1("roygbv"), 11);
        assert_eq!(part1("vbgyor"), 30);
        assert_eq!(part1("vvvvvv"), 35);
    }

    #[test]
    fn part2_examples() {
        assert_eq!(part2("rybryb"), 32);
        assert_eq!(part2("vrvbvg"), 33);
        assert_eq!(part2("groovyyoyo"), 55);
        assert_eq!(part2("roygbvroygbvroygbv"), 103);
    }
}
