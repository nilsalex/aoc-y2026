extern crate test;

const INPUT: &[u8] = include_bytes!("../inputs/day02.txt");

const COLORS: usize = 6;

const COLOR: [u8; 256] = {
    let mut table = [255u8; 256];
    table[b'r' as usize] = 0;
    table[b'o' as usize] = 1;
    table[b'y' as usize] = 2;
    table[b'g' as usize] = 3;
    table[b'b' as usize] = 4;
    table[b'v' as usize] = 5;
    table
};

const DIST: [[u8; COLORS]; COLORS] = {
    let mut table = [[0u8; COLORS]; COLORS];
    let mut from = 0;
    while from < COLORS {
        let mut to = 0;
        while to < COLORS {
            let d = (to + COLORS - from) % COLORS;
            table[from][to] = if d == 0 { COLORS } else { d } as u8;
            to += 1;
        }
        from += 1;
    }
    table
};

pub fn part1(input: &[u8]) -> usize {
    let mut prev = 0usize;
    let mut wraps = 0usize;

    for &b in input {
        let next = COLOR[b as usize] as usize;
        wraps += (next <= prev) as usize;
        prev = next;
    }

    prev + COLORS * wraps
}

pub fn part2(input: &[u8]) -> usize {
    let mut hist = [0usize; COLORS];

    for &b in input {
        hist[COLOR[b as usize] as usize] += 1;
    }

    let mut unvisited = [false; COLORS];
    for i in 0..COLORS {
        unvisited[i] = hist[i] != 0;
    }

    let mut prev = 0usize;
    let mut cur = 0usize;
    let mut steps = 0usize;

    loop {
        if !unvisited[cur] {
            cur = if cur == 0 { COLORS - 1 } else { cur - 1 };
            if cur == prev {
                break;
            }
            continue;
        }

        steps += DIST[prev][cur] as usize + COLORS * (hist[cur] - 1);
        prev = cur;
        unvisited[cur] = false;
    }

    steps
}

pub fn main() {
    let input = INPUT.trim_ascii_end();

    println!("{}", part1(input));
    println!("{}", part2(input));
}

#[cfg(test)]
mod tests {
    use super::*;
    use test::Bencher;

    const TEST_INPUT_1: &[u8] = include_bytes!("../test_inputs/day02_1.txt");
    const TEST_INPUT_2: &[u8] = include_bytes!("../test_inputs/day02_2.txt");

    #[test]
    fn test_part1() {
        let input = TEST_INPUT_1.trim_ascii_end();
        assert_eq!(part1(input), 16);
    }

    #[test]
    fn test_part2() {
        let input = TEST_INPUT_2.trim_ascii_end();
        assert_eq!(part2(input), 103);
    }

    #[bench]
    fn bench_part1(b: &mut Bencher) {
        let input = INPUT.trim_ascii_end();
        b.iter(|| part1(input))
    }

    #[bench]
    fn bench_part2(b: &mut Bencher) {
        let input = INPUT.trim_ascii_end();
        b.iter(|| part2(input))
    }
}
