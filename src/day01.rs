extern crate test;

const INPUT: &[u8] = include_bytes!("../inputs/day01.txt");

const POWERS_OF_TEN: [usize; 6] = [1, 10, 100, 1000, 10000, 100000];

fn usize_from_bytes(bytes: &[u8]) -> usize {
    bytes.iter().rev().enumerate().fold(0, |acc, (ix, x)| {
        acc + (x & 0x0f) as usize * POWERS_OF_TEN[ix]
    })
}

pub fn part1(input: &[u8]) -> usize {
    let mut nums = input
        .split(|c| *c == b'\n')
        .map(|l| (usize_from_bytes(l), 1))
        .collect::<Vec<(usize, usize)>>();

    nums.sort();

    let mut i = 0_usize;
    let mut j = 0_usize;

    loop {
        j += 1;

        if j + 1 > nums.len() {
            break;
        }

        let n_i = nums[i].0;
        let n_j = nums[j].0;

        if n_i == n_j {
            nums[i].1 += 1;
        } else {
            i += 1;
            nums[i].0 = n_j;
        }
    }

    nums.resize(i + 1, (0, 0));

    nums.sort_by_key(|p| p.1);

    nums.iter().rev().take(3).fold(1, |acc, &(n, _)| acc * n)
}

pub fn part2(input: &[u8]) -> usize {
    let mut nums = input
        .split(|c| *c == b'\n')
        .map(|l| (usize_from_bytes(l), 1))
        .collect::<Vec<(usize, usize)>>();

    nums.sort();

    let mut i = 0_usize;
    let mut j = 0_usize;

    loop {
        j += 1;

        if j + 1 > nums.len() {
            break;
        }

        let n_i = nums[i].0;
        let n_j = nums[j].0;

        if n_i == n_j {
            nums[i].1 += 1;
        } else {
            i += 1;
            nums[i].0 = n_j;
        }
    }

    nums.resize(i + 1, (0, 0));

    nums.sort_by_key(|p| p.1);

    nums.iter().take(3).fold(1, |acc, &(n, _)| acc * n)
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

    const TEST_INPUT: &[u8] = include_bytes!("../test_inputs/day01.txt");

    #[test]
    fn test_part1() {
        let input = TEST_INPUT.trim_ascii_end();
        assert_eq!(part1(input), 186276);
    }

    #[test]
    fn test_part2() {
        let input = TEST_INPUT.trim_ascii_end();
        assert_eq!(part2(input), 193050);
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
