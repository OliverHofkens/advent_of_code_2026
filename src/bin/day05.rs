use std::collections::{HashSet, VecDeque};

use aoc26::read_input;

#[derive(Debug)]
enum Op {
    Append(u64),
    Mult(u64),
    Div(u64),
    Repl(String, String),
    Oct,
    Bksp,
}

fn parse_ops(input: &str) -> Vec<Op> {
    let mut res = Vec::new();
    for btn in input.split_whitespace() {
        let label = btn.strip_circumfix("[", "]").unwrap();

        let op = match label {
            "oct" => Op::Oct,
            "bksp" => Op::Bksp,
            lab if lab.len() == 1 => Op::Append(lab.parse().unwrap()),
            lab if lab.starts_with('*') => {
                Op::Mult(lab.strip_prefix('*').unwrap().parse().unwrap())
            }
            lab if lab.starts_with('/') => Op::Div(lab.strip_prefix('/').unwrap().parse().unwrap()),
            lab if lab.contains("->") => {
                let mut parts = lab.split("->");
                Op::Repl(
                    parts.next().unwrap().to_string(),
                    parts.next().unwrap().to_string(),
                )
            }
            lab => panic!("Unknown button {lab}!"),
        };

        res.push(op);
    }
    res
}

fn apply(state: u64, op: &Op) -> u64 {
    match op {
        Op::Append(a) => {
            if state > 999 {
                state
            } else {
                state * 10 + a
            }
        }
        Op::Mult(m) => {
            let res = state * m;
            if res > 9999 { state } else { res }
        }
        Op::Div(d) => state / d,
        Op::Repl(a, b) => {
            let repr = state.to_string().replace(a, b);
            repr.parse().unwrap()
        }
        Op::Oct => {
            let repr = format!("{state:o}");
            let res = repr.parse().unwrap();
            if res > 9999 { state } else { res }
        }
        Op::Bksp => state / 10,
    }
}

fn part1(input: &str) -> u64 {
    let ops = parse_ops(input);
    let mut seen: HashSet<u64> = HashSet::from([0]);
    let mut last_round = seen.clone();

    for _i in 0..3 {
        // Press each button for each state and record the result:
        for state in &last_round {
            for op in &ops {
                let res = apply(*state, op);
                seen.insert(res);
            }
        }
        last_round = seen.clone();
    }

    seen.iter().sum()
}

fn part2(input: &str) -> u64 {
    let ops = parse_ops(input);
    let mut seen: HashSet<u64> = HashSet::from([0]);
    let mut queue: VecDeque<u64> = VecDeque::from([0]);

    while let Some(num) = queue.pop_front() {
        // Press each button, if an unseen number pops up, add it to the queue.
        for op in &ops {
            let res = apply(num, op);
            if seen.insert(res) {
                queue.push_back(res);
            }
        }
    }

    seen.iter().sum()
}

fn main() {
    let input = read_input(5);
    println!("part 1: {}", part1(&input));
    println!("part 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = include_str!("../../examples/day05.txt");

    #[test]
    fn basic_operation_examples() {
        assert_eq!(apply(0, &Op::Append(3)), 3);
        assert_eq!(apply(3, &Op::Append(3)), 33);

        assert_eq!(apply(0, &Op::Mult(11)), 0);
        assert_eq!(apply(123, &Op::Mult(11)), 1353);

        assert_eq!(apply(118, &Op::Div(7)), 16);
        assert_eq!(apply(16, &Op::Div(7)), 2);

        assert_eq!(apply(101, &Op::Repl("1".to_string(), "8".to_string())), 808);
        assert_eq!(apply(0, &Op::Repl("0".to_string(), "8".to_string())), 8);

        assert_eq!(apply(123, &Op::Oct), 173);
        assert_eq!(apply(173, &Op::Oct), 255);

        assert_eq!(apply(26, &Op::Bksp), 2);
        assert_eq!(apply(2, &Op::Bksp), 0);
        assert_eq!(apply(0, &Op::Bksp), 0);
    }

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), 4268);
    }

    #[test]
    fn microwave_limit() {
        assert_eq!(apply(9999, &Op::Append(1)), 9999);
        assert_eq!(apply(9999, &Op::Mult(2)), 9999);
        assert_eq!(apply(9999, &Op::Oct), 9999);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), 35332647);
    }
}
