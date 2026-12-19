extern crate test;

use std::collections::HashMap;

const INPUT: &[u8] = include_bytes!("../inputs/day01.txt");

const POWERS_OF_TEN: [i32; 6] = [1, 10, 100, 1000, 10000, 100000];

fn i32_from_bytes(bytes: &[u8]) -> i32 {
    bytes.iter().rev().enumerate().fold(0, |acc, (ix, x)| {
        acc + (x & 0x0f) as i32 * POWERS_OF_TEN[ix]
    })
}

pub fn part1(input: &[u8]) -> usize {
    let mut hist = HashMap::<i32, usize>::new();

    input
        .split(|c| *c == b'\n')
        .map(i32_from_bytes)
        .for_each(|i| {
            if let Some(c) = hist.get_mut(&i) {
                *c += 1;
            } else {
                hist.insert(i, 1);
            }
        });

    let mut sorted = hist.iter().map(|(&k, &v)| (v, k)).collect::<Vec<(usize, i32)>>();

    sorted.sort();

    sorted.iter().rev().take(3).fold(1_i32, |acc, &(_, i)| acc * i) as usize
}

pub fn part2(input: &[u8]) -> usize {
    let mut hist = HashMap::<i32, usize>::new();

    input
        .split(|c| *c == b'\n')
        .map(i32_from_bytes)
        .for_each(|i| {
            if let Some(c) = hist.get_mut(&i) {
                *c += 1;
            } else {
                hist.insert(i, 1);
            }
        });

    let mut sorted = hist.iter().map(|(&k, &v)| (v, k)).collect::<Vec<(usize, i32)>>();

    sorted.sort();

    sorted.iter().take(3).fold(1_i32, |acc, &(_, i)| acc * i) as usize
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
