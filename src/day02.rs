extern crate test;

const INPUT: &[u8] = include_bytes!("../inputs/day02.txt");

fn u8_to_i32(b: &u8) -> i32 {
    match b {
        b'r' => 0,
        b'o' => 1,
        b'y' => 2,
        b'g' => 3,
        b'b' => 4,
        b'v' => 5,
        _ => panic!(),
    }
}

pub fn part1(input: &[u8]) -> usize {
    input
        .iter()
        .map(u8_to_i32)
        .fold((0_i32, 0_usize), |(pos, steps), i| {
            (i, steps + ((i - pos - 1).rem_euclid(6) + 1) as usize)
        })
        .1
}

pub fn part2(input: &[u8]) -> usize {
    let mut hist = [0; 6];
    let mut used = [true; 6];

    input.iter().map(u8_to_i32).for_each(|i| {
        hist[i as usize] += 1;
        used[i as usize] = false;
    });

    let mut prev = 0_usize;
    let mut cur = 0_usize;
    let mut steps = 0_usize;

    loop {
        if used[cur] {
            cur = (cur + 6 - 1).rem_euclid(6);
            if cur == prev {
                break;
            }
            continue;
        }

        steps += (cur + 6 - prev - 1).rem_euclid(6) + 1 + 6 * (hist[cur] - 1);
        prev = cur;
        used[cur] = true;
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
