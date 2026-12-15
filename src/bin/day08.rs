use aoc26::read_input;

fn parse(input: &str) -> (&str, usize, usize) {
    let mut lines = input.lines();

    let seed = lines.next().unwrap().rsplit_once(": ").unwrap().1;
    let start: usize = lines
        .next()
        .unwrap()
        .rsplit_once(": ")
        .unwrap()
        .1
        .parse()
        .unwrap();
    let len: usize = lines
        .next()
        .unwrap()
        .rsplit_once(": ")
        .unwrap()
        .1
        .parse()
        .unwrap();

    (seed, start, len)
}

fn part1(input: &str) -> String {
    let (seed, start, len) = parse(input);
    println!("Seed: {seed}");
    println!("Start: {start}");
    println!("Length: {len}");

    let required_len = start + len;
    let mut buf: String = seed.to_string();
    let mut i: usize = 0;

    while buf.len() < required_len {
        let pat: String = buf[i..2 * i + 1].chars().rev().collect();
        buf.push_str(&pat);
        i += 1;
    }

    buf[start - 1..required_len - 1].to_string()
}

fn part2(input: &str) -> String {
    String::new()
}

fn main() {
    let input = read_input(8);
    println!("part 1: {}", part1(&input));
    println!("part 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = include_str!("../../examples/day08.txt");

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), "dceacbed");
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), "");
    }
}
