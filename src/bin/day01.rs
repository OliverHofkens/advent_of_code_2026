use aoc26::collections::MultiSet;
use aoc26::read_input;

fn part1(input: &str) -> u32 {
    let mut ms: MultiSet<u32> = MultiSet::new();

    for line in input.lines() {
        let item: u32 = line.parse().unwrap();
        ms.add(item);
    }

    ms.top_n(3)
        .into_iter()
        .reduce(|acc, item| acc * item)
        .unwrap()
}

fn part2(input: &str) -> u32 {
    let mut ms: MultiSet<u32> = MultiSet::new();

    for line in input.lines() {
        let item: u32 = line.parse().unwrap();
        ms.add(item);
    }

    ms.bottom_n(3)
        .into_iter()
        .reduce(|acc, item| acc * item)
        .unwrap()
}

fn main() {
    let input = read_input(1);
    println!("part 1: {}", part1(&input));
    println!("part 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = include_str!("../../examples/day01.txt");

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), 186276);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), 193050);
    }
}
