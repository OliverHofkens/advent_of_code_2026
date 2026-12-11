use std::collections::{HashSet, VecDeque};

use aoc26::read_input;

fn part1(input: &str) -> usize {
    let mut count: usize = 0;

    for pattern in input.lines() {
        let mut colors: HashSet<char> = pattern.chars().filter(|c| *c != '?').collect();
        if colors.is_empty() {
            colors.insert('r');
        }
        let mut pat_chars = pattern.chars();

        // Kickstart our queue with the first char
        let mut solutions: VecDeque<String> = match pat_chars.next() {
            Some(p) if p == '?' => {
                VecDeque::from(colors.iter().map(|c| c.to_string()).collect::<Vec<_>>())
            }
            Some(p) => VecDeque::from(vec![p.to_string()]),
            None => panic!("No pattern!"),
        };

        // I think we want a breadth-first search, otherwise the ????b???? case would suck
        while let Some(mut solution) = solutions.pop_front() {
            if try_construct(pattern, &solution) {
                println!("> Printed {pattern} with {solution}");
                count += solution.len();
                break;
            }

            // Add options with the next char:
            let next_char = pattern.chars().nth(solution.len());
            match next_char {
                Some(p) if p == '?' => {
                    for c in &colors {
                        let mut s = solution.clone();
                        s.push(*c);
                        solutions.push_back(s);
                    }
                }
                Some(p) => {
                    solution.push(p);
                    solutions.push_back(solution);
                }
                None => continue,
            }
        }
    }

    count
}

fn try_construct(pattern: &str, solution: &str) -> bool {
    println!("{pattern} < trying {solution}");
    for (p, s) in pattern.chars().zip(solution.chars().cycle()) {
        if p == '?' {
            continue;
        }
        if p != s {
            return false;
        }
    }
    true
}

fn part2(input: &str) -> usize {
    0
}

fn main() {
    let input = read_input(4);
    println!("part 1: {}", part1(&input));
    println!("part 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = include_str!("../../examples/day04.txt");

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), 16);
    }

    #[test]
    fn part1_lines() {
        assert_eq!(part1("rgbrgbrgbr"), 3);
        assert_eq!(part1("?rv"), 2);
        assert_eq!(part1("o??v???y"), 5);
        assert_eq!(part1("??bg?v??"), 4);
        assert_eq!(part1("??b?????"), 1);
        assert_eq!(part1("???"), 1);
    }
}
