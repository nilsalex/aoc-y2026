extern crate test;

const INPUT: &[u8] = include_bytes!("../inputs/day04.txt");

fn check_cycle_from_start(xs: &[u8], len: usize, start: usize) -> bool {
    let mut val = 255;
    let mut it = start;

    loop {
        if it >= xs.len() {
            return true;
        }

        let cur_val = if xs[it] == b'?' { 255 } else { xs[it] };
        if val < 255 && cur_val < 255 && cur_val != val {
            return false;
        }

        if cur_val < 255 {
            val = cur_val;
        }

        it += len;
    }
}

fn check_cycle(xs: &[u8], len: usize) -> bool {
    for start in 0..len {
        if !check_cycle_from_start(xs, len, start) {
            return false;
        }
    }
    true
}

fn find_cycle(xs: &[u8]) -> usize {
    let mut len = 0;

    loop {
        len += 1;
        if check_cycle(xs, len) {
            break;
        }
    }

    len
}

pub fn part1(input: &[u8]) -> usize {
    input.split(|c| *c == b'\n').map(find_cycle).sum()
}

pub fn part2(input: &[u8]) -> usize {
    find_cycle(
        &input
            .iter()
            .filter(|c| **c != b'\n')
            .cloned()
            .collect::<Vec<u8>>(),
    )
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

    const TEST_INPUT_1: &[u8] = include_bytes!("../test_inputs/day04_1.txt");
    const TEST_INPUT_2: &[u8] = include_bytes!("../test_inputs/day04_2.txt");

    #[test]
    fn test_part1() {
        let input = TEST_INPUT_1.trim_ascii_end();
        assert_eq!(part1(input), 16);
    }

    #[test]
    fn test_part2() {
        let input = TEST_INPUT_2.trim_ascii_end();
        assert_eq!(part2(input), 16);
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
