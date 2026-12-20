extern crate test;

const INPUT: &[u8] = include_bytes!("../inputs/day03.txt");

pub fn part1(input: &[u8]) -> usize {
    let grid = input.split(|c| *c == b'\n').collect::<Vec<&[u8]>>();

    assert_eq!(grid.len(), grid[0].len());

    let n = grid.len();

    let mut res = 0;

    for i in 0..n - 1 {
        for j in 0..n - 1 {
            if grid[i][j] != b'#' {
                continue;
            }
            for k in 1..std::cmp::min(n - i, n - j) {
                if grid[i + k][j] != b'#' {
                    continue;
                }
                if grid[i][j + k] != b'#' {
                    continue;
                }
                if grid[i + k][j + k] != b'#' {
                    continue;
                }
                res += 1;
            }
        }
    }

    res
}

pub fn part2(input: &[u8]) -> usize {
    let grid = input.split(|c| *c == b'\n').collect::<Vec<&[u8]>>();

    assert_eq!(grid.len(), grid[0].len());

    let n = grid.len();

    let mut res = 0;

    for i in 0..n - 1 {
        for j in 0..n - 1 {
            if grid[i][j] != b'#' {
                continue;
            }
            for k in 1..std::cmp::min(n - i, n - j) {
                for l in 0..=k {
                    if j + l >= n || grid[i + k][j + l] != b'#' {
                        continue;
                    }
                    if l > i + k || j + k + l >= n || grid[i + k - l][j + k + l] != b'#' {
                        continue;
                    }
                    if l > i || grid[i - l][j + k] != b'#' {
                        continue;
                    }
                    res += 1;
                }
                for l in 1..k {
                    if l > j || grid[i + k][j - l] != b'#' {
                        continue;
                    }
                    if l > j + k || i + k + l >= n || grid[i + k + l][j + k - l] != b'#' {
                        continue;
                    }
                    if i + l >= n || grid[i + l][j + k] != b'#' {
                        continue;
                    }
                    res += 1;
                }
                // for l in 1..std::cmp::min(i, j) {
                //     if grid[i + k][j] != b'#' {
                //         continue;
                //     }
                //     if grid[i][j + k] != b'#' {
                //         continue;
                //     }
                //     if grid[i + k][j + k] != b'#' {
                //         continue;
                //     }
                //     res += 1;
                // }
            }
        }
    }

    res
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

    const TEST_INPUT_1: &[u8] = include_bytes!("../test_inputs/day03_1.txt");
    const TEST_INPUT_2: &[u8] = include_bytes!("../test_inputs/day03_2.txt");

    #[test]
    fn test_part1() {
        let input = TEST_INPUT_1.trim_ascii_end();
        assert_eq!(part1(input), 5);
    }

    #[test]
    fn test_part2() {
        let input = TEST_INPUT_2.trim_ascii_end();
        assert_eq!(part2(input), 196);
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
