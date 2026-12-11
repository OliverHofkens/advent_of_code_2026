use std::collections::BTreeSet;

use aoc26::read_input;

fn part1(input: &str) -> usize {
    let map: Vec<Vec<char>> = input.lines().map(|line| line.chars().collect()).collect();

    let mut count: usize = 0;

    for (i, line) in map.iter().enumerate() {
        for (j, c) in line.iter().enumerate() {
            if *c != '#' {
                continue;
            }

            // Find next trees on line
            for (next_i, c) in line.iter().skip(j + 1).enumerate() {
                if *c != '#' {
                    continue;
                }
                let dist_i = next_i + 1;

                let search_line = i + dist_i;
                if search_line > (map.len() - 1) {
                    continue;
                }

                // Check down from current pos at dist i, and down from found pos at dist i
                if map[search_line][j] == '#' && map[search_line][j + dist_i] == '#' {
                    count += 1;
                }
            }
        }
    }

    count
}

fn part2(input: &str) -> usize {
    let trees: BTreeSet<(isize, isize)> = input
        .lines()
        .enumerate()
        .flat_map(|(i, line)| {
            line.chars()
                .enumerate()
                .filter(|(_j, c)| *c == '#')
                .map(move |(j, _c)| (i as isize, j as isize))
        })
        .collect();

    let mut count = 0usize;

    for (i, j) in trees.iter() {
        // Test every point right and down from current tree:
        for (i2, j2) in trees.iter().filter(|(i2, j2)| i2 >= i && j2 > j) {
            let dj = j2 - j;
            let di = i2 - i;

            if dj == 0 && di == 0 {
                continue;
            }

            // We've found the next clockwise point and it's distance.
            // So we can now test if the two other points of the square exist
            // The next clockwise point is lower by the horizontal distance, and more left by the
            // vertical distance:
            let i3 = i2 + dj;
            let j3 = j2 - di;

            // The final point is higher by the horizontal distance and more left by the vertical distance:
            let i4 = i + dj;
            let j4 = j - di;

            if trees.contains(&(i3, j3)) && trees.contains(&(i4, j4)) {
                count += 1;
            }
        }
    }

    count
}

fn main() {
    let input = read_input(3);
    println!("part 1: {}", part1(&input));
    println!("part 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    const MAP1: &str = include_str!("../../examples/day03-1.txt");
    const MAP2: &str = include_str!("../../examples/day03-2.txt");
    const MAP3: &str = include_str!("../../examples/day03-3.txt");
    const MAP4: &str = include_str!("../../examples/day03-4.txt");

    #[test]
    fn part1_examples_1() {
        assert_eq!(part1(MAP1), 1);
        assert_eq!(part1(MAP2), 1);
        assert_eq!(part1(MAP3), 1);
        assert_eq!(part1(MAP4), 1);
    }

    const MAP5: &str = include_str!("../../examples/day03-5.txt");
    const MAP6: &str = include_str!("../../examples/day03-6.txt");
    const MAP7: &str = include_str!("../../examples/day03-7.txt");
    const MAP8: &str = include_str!("../../examples/day03-8.txt");

    #[test]
    fn part1_examples_2() {
        assert_eq!(part1(MAP5), 2);
        assert_eq!(part1(MAP6), 2);
        assert_eq!(part1(MAP7), 2);
        assert_eq!(part1(MAP8), 2);
    }

    const MAP9: &str = include_str!("../../examples/day03-9.txt");

    #[test]
    fn part1_examples_5() {
        assert_eq!(part1(MAP9), 5);
    }

    const MAP10: &str = include_str!("../../examples/day03-10.txt");
    const MAP11: &str = include_str!("../../examples/day03-11.txt");
    const MAP12: &str = include_str!("../../examples/day03-12.txt");

    #[test]
    fn part2_examples_1() {
        assert_eq!(part2(MAP1), 1);
        assert_eq!(part2(MAP10), 1);
        assert_eq!(part2(MAP11), 1);
        assert_eq!(part2(MAP12), 1);
    }

    #[test]
    fn part2_examples_2() {
        assert_eq!(part2(MAP1), 1);
        assert_eq!(part2(MAP10), 1);
        assert_eq!(part2(MAP11), 1);
        assert_eq!(part2(MAP12), 1);
    }
}
