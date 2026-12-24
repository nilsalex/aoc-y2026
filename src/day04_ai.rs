extern crate test;

use std::cell::RefCell;

const INPUT: &[u8] = include_bytes!("../inputs/day04.txt");

#[inline(always)]
fn find_cycle(xs: &[u8]) -> usize {
    let n = xs.len();
    if n == 0 {
        return 1;
    }

    'lens: for len in 1..=n {
        for start in 0..len {
            let mut val = 0u8;
            let mut i = start;

            while i < n {
                // SAFETY: `i < n` is checked by the loop condition.
                let b = unsafe { *xs.get_unchecked(i) };
                if b != b'?' {
                    if val != 0 && b != val {
                        continue 'lens;
                    }
                    val = b;
                }
                i += len;
            }
        }

        return len;
    }

    n
}

pub fn part1(input: &[u8]) -> usize {
    input.split(|c| *c == b'\n').map(find_cycle).sum()
}

thread_local! {
    static CONCAT: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
}

pub fn part2(input: &[u8]) -> usize {
    CONCAT.with(|cell| {
        let mut buf = cell.borrow_mut();
        buf.clear();
        let len = input.len();
        buf.reserve(len);
        // SAFETY: `buf` has capacity for `len` bytes; we only write within it
        // and set the length to the number of bytes actually copied.
        unsafe {
            let src = input.as_ptr();
            let dst = buf.as_mut_ptr();
            let mut out = 0usize;
            for i in 0..len {
                let b = *src.add(i);
                *dst.add(out) = b;
                out += (b != b'\n') as usize;
            }
            buf.set_len(out);
        }
        find_cycle(&buf)
    })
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
