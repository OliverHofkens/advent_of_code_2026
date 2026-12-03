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
    0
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

    #[test]
    fn part2_example() {
        // assert_eq!(part2(EXAMPLE), 0);
    }
}
