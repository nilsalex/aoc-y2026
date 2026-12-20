extern crate test;

use std::cell::RefCell;

const INPUT: &[u8] = include_bytes!("../inputs/day01.txt");

const INITIAL_CAP: usize = 1024;

#[inline(always)]
fn hash(key: usize) -> usize {
    key
}

struct Table {
    keys: Vec<usize>,
    counts: Vec<u32>,
    used: Vec<usize>,
}

impl Table {
    fn new() -> Self {
        let cap = INITIAL_CAP;
        Self {
            keys: vec![0; cap],
            counts: vec![0; cap],
            used: Vec::with_capacity(cap / 2),
        }
    }

    #[inline(always)]
    fn add(&mut self, val: usize) {
        'retry: loop {
            let mask = self.counts.len() - 1;
            let mut idx = hash(val) & mask;

            loop {
                // SAFETY: `idx` is always masked to `counts.len() - 1`.
                let count = unsafe { *self.counts.get_unchecked(idx) };
                if count == 0 {
                    if self.used.len() * 2 >= self.counts.len() {
                        self.grow();
                        continue 'retry;
                    }
                    // SAFETY: `idx < counts.len()` by construction.
                    unsafe {
                        *self.keys.get_unchecked_mut(idx) = val;
                        *self.counts.get_unchecked_mut(idx) = 1;
                    }
                    self.used.push(idx);
                    return;
                }
                // SAFETY: occupied slots always have an initialized key.
                if unsafe { *self.keys.get_unchecked(idx) } == val {
                    // SAFETY: `idx < counts.len()` by construction.
                    unsafe {
                        *self.counts.get_unchecked_mut(idx) += 1;
                    }
                    return;
                }
                idx = (idx + 1) & mask;
            }
        }
    }

    #[cold]
    fn grow(&mut self) {
        let new_cap = self.counts.len() * 2;
        let mask = new_cap - 1;
        let mut keys = vec![0usize; new_cap];
        let mut counts = vec![0u32; new_cap];
        let mut used = Vec::with_capacity(new_cap / 2);

        for &old_idx in &self.used {
            // SAFETY: `old_idx` came from a previously occupied slot.
            let key = unsafe { *self.keys.get_unchecked(old_idx) };
            let count = unsafe { *self.counts.get_unchecked(old_idx) };
            let mut idx = hash(key) & mask;
            while counts[idx] != 0 {
                idx = (idx + 1) & mask;
            }
            keys[idx] = key;
            counts[idx] = count;
            used.push(idx);
        }

        self.keys = keys;
        self.counts = counts;
        self.used = used;
    }
}

thread_local! {
    static TABLE: RefCell<Table> = RefCell::new(Table::new());
}

fn solve<const TOP: bool>(input: &[u8]) -> usize {
    TABLE.with(|cell| {
        let mut table = cell.borrow_mut();

        let mut val = 0usize;
        let mut last = 0u8;
        for &b in input {
            if b >= b'0' {
                val = val * 10 + (b - b'0') as usize;
            } else {
                table.add(val);
                val = 0;
            }
            last = b;
        }
        if !input.is_empty() && last >= b'0' {
            table.add(val);
        }

        let mut best = if TOP {
            [(0u32, 0usize); 3]
        } else {
            [(u32::MAX, usize::MAX); 3]
        };

        for u in 0..table.used.len() {
            // SAFETY: `u < table.used.len()`.
            let idx = unsafe { *table.used.get_unchecked(u) };
            // SAFETY: `idx` came from an occupied slot.
            let key = unsafe { *table.keys.get_unchecked(idx) };
            let count = unsafe { *table.counts.get_unchecked(idx) };
            // Reset the slot while scanning so the table is empty for the next call.
            unsafe {
                *table.counts.get_unchecked_mut(idx) = 0;
            }
            let item = (count, key);

            if TOP {
                if item > best[2] {
                    if item > best[0] {
                        best[2] = best[1];
                        best[1] = best[0];
                        best[0] = item;
                    } else if item > best[1] {
                        best[2] = best[1];
                        best[1] = item;
                    } else {
                        best[2] = item;
                    }
                }
            } else if item < best[2] {
                if item < best[0] {
                    best[2] = best[1];
                    best[1] = best[0];
                    best[0] = item;
                } else if item < best[1] {
                    best[2] = best[1];
                    best[1] = item;
                } else {
                    best[2] = item;
                }
            }
        }

        let take = table.used.len().min(3);
        let result = best[..take].iter().fold(1usize, |acc, &(_, v)| acc * v);
        table.used.clear();
        result
    })
}

pub fn part1(input: &[u8]) -> usize {
    solve::<true>(input)
}

pub fn part2(input: &[u8]) -> usize {
    solve::<false>(input)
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
