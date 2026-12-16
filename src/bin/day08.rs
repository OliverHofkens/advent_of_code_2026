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

fn produced_in_iter(seed_len: usize, idx: usize) -> usize {
    // Figure out in which iteration of the algorithm an index is produced.
    // We can figure this out since the length ADDED increases by 1 every iteration.
    // I.e. the triangular numbers!
    if idx < seed_len {
        0
    } else {
        let j = (idx - seed_len) as i64;

        // We're looking for iter i where i(i+1)/2 <= j.
        // Rearrange to:
        // i^2 + i - 2j <= 0
        // Which is a quadratic equation!
        // Solving for i
        ((-1 + (1 - 4 * -2 * j).isqrt()) / 2) as usize + 1
    }
}

fn batch_end(seed_len: usize, iter: usize) -> usize {
    // The end index of where a batch produced by `iter` starts
    (seed_len - 1) + ((iter * (iter + 1)) / 2)
}

fn map_index(seed_len: usize, idx: usize) -> usize {
    // From a high index, work backwards to find to which index within the seed that maps:

    // This is the pattern the mapping has to follow, with ^ denoting where a new iteration
    // had started.
    // 0 ^ 2 1 ^ 4 3 2 ^ 6 5 4 3

    // We need to keep remapping until we're in bounds of the original seed.
    let mut res = idx;
    while res >= seed_len {
        // If we know in which iteration the index is produced
        let iter = produced_in_iter(seed_len, res);
        // We can calculate the bounds of what that iteration produced
        let boundary = batch_end(seed_len, iter);
        // Then we derive that this index is the nth char of this batch (from the end)
        let batch_idx = boundary - res;

        // Since the source of batch i starts at index i-1,
        // we can now derive the mapped index.
        let src_start = iter - 1;
        res = src_start + batch_idx
    }

    res
}

fn part2(input: &str) -> String {
    let (seed, mut start, len) = parse(input);
    start += 100000000000000;

    println!("Seed: {seed}");
    println!("Start: {start}");
    println!("Length: {len}");

    let mut pass = String::new();

    // We know that all data appears in the seed, and that each char of
    // the password can somehow be mapped back to that:
    for idx in (start - 1)..(start - 1 + len) {
        let seed_idx = map_index(seed.len(), idx);
        pass.push(seed.chars().nth(seed_idx).unwrap());
    }

    pass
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

    const SEED_LEN: usize = 5;

    #[test]
    fn produced_in_iter_manual_examples() {
        assert_eq!(produced_in_iter(SEED_LEN, 0), 0);
        assert_eq!(produced_in_iter(SEED_LEN, 4), 0);

        assert_eq!(produced_in_iter(SEED_LEN, 5), 1);

        assert_eq!(produced_in_iter(SEED_LEN, 6), 2);
        assert_eq!(produced_in_iter(SEED_LEN, 7), 2);

        assert_eq!(produced_in_iter(SEED_LEN, 8), 3);
        assert_eq!(produced_in_iter(SEED_LEN, 9), 3);
        assert_eq!(produced_in_iter(SEED_LEN, 10), 3);
    }

    #[test]
    fn batch_end_manual_examples() {
        assert_eq!(batch_end(SEED_LEN, 0), 4);
        assert_eq!(batch_end(SEED_LEN, 1), 5);
        assert_eq!(batch_end(SEED_LEN, 2), 7);
        assert_eq!(batch_end(SEED_LEN, 3), 10);
    }

    #[test]
    fn map_index_within_seed() {
        assert_eq!(map_index(SEED_LEN, 0), 0);
        assert_eq!(map_index(SEED_LEN, 4), 4);
    }

    #[test]
    fn map_index_manual_examples() {
        assert_eq!(map_index(SEED_LEN, 5), 0);

        assert_eq!(map_index(SEED_LEN, 6), 2);
        assert_eq!(map_index(SEED_LEN, 7), 1);

        assert_eq!(map_index(SEED_LEN, 8), 4);
        assert_eq!(map_index(SEED_LEN, 9), 3);
        assert_eq!(map_index(SEED_LEN, 10), 2);

        assert_eq!(map_index(SEED_LEN, 11), 2);
        assert_eq!(map_index(SEED_LEN, 12), 0);
        assert_eq!(map_index(SEED_LEN, 13), 4);
        assert_eq!(map_index(SEED_LEN, 14), 3);
    }

    #[test]
    fn map_index_example_part_1() {
        assert_eq!(map_index(SEED_LEN, 59), 3);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), "edebcaac");
    }
}
