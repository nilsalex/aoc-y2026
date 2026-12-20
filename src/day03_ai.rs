extern crate test;

const INPUT: &[u8] = include_bytes!("../inputs/day03.txt");

// (column, row + column, row - column)
type Cell = (i32, i32, i32);

struct Grid {
    occupied: Vec<u8>,
    row_cols: Vec<Vec<usize>>,
    parity_cells: [Vec<Cell>; 2],
    n: usize,
}

impl Grid {
    fn new(input: &[u8]) -> Self {
        let lines: Vec<&[u8]> = input.split(|&b| b == b'\n').collect();
        assert_eq!(lines.len(), lines[0].len());
        let n = lines.len();

        let mut occupied = vec![0u8; n * n];
        let mut row_cols = vec![Vec::new(); n];
        let mut parity_cells = [Vec::new(), Vec::new()];

        for (r, line) in lines.iter().enumerate() {
            for (c, &b) in line.iter().enumerate() {
                if b == b'#' {
                    occupied[r * n + c] = 1;
                    row_cols[r].push(c);
                    let ri = r as i32;
                    let ci = c as i32;
                    parity_cells[((ri + ci) & 1) as usize].push((ci, ri + ci, ri - ci));
                }
            }
        }

        Self {
            occupied,
            row_cols,
            parity_cells,
            n,
        }
    }
}

pub fn part1(input: &[u8]) -> usize {
    let grid = Grid::new(input);
    let n = grid.n;
    let mut count = 0usize;

    // Every axis-aligned square is determined by a pair of '#' cells in its top row.
    for (r, cols) in grid.row_cols.iter().enumerate() {
        for a in 0..cols.len() {
            let c1 = cols[a];
            for &c2 in &cols[a + 1..] {
                let r2 = r + (c2 - c1);
                if r2 < n && grid.occupied[r2 * n + c1] != 0 && grid.occupied[r2 * n + c2] != 0 {
                    count += 1;
                }
            }
        }
    }

    count
}

pub fn part2(input: &[u8]) -> usize {
    let grid = Grid::new(input);
    let n = grid.n;
    let limit = (n * 2) as u32;
    let row_base: Vec<usize> = (0..n).map(|r| r * n).collect();
    let mut count = 0usize;

    // Diagonal endpoints of an integer square must have the same checkerboard
    // parity. Each square has two diagonals; requiring c2 > c1 selects one.
    for parity in 0..2 {
        let cells = &grid.parity_cells[parity];
        for a in 0..cells.len().saturating_sub(1) {
            // SAFETY: `a < cells.len()`.
            let (c1, u1, v1) = unsafe { *cells.get_unchecked(a) };
            // SAFETY: `a + 1 <= cells.len()`.
            let rest = unsafe { cells.get_unchecked(a + 1..) };

            for &(c2, u2, v2) in rest {
                if c2 <= c1 {
                    continue;
                }

                // Other corners, with coordinates doubled:
                // r3 = (r1+r2-dc)/2 etc., rewritten via u=r+c, v=r-c.
                let r3n = u1 + v2;
                let c3n = u2 - v1;
                let r4n = u2 + v1;
                let c4n = u1 - v2;

                if ((r3n as u32) < limit)
                    & ((c3n as u32) < limit)
                    & ((r4n as u32) < limit)
                    & ((c4n as u32) < limit)
                {
                    let r3 = (r3n >> 1) as usize;
                    let c3 = (c3n >> 1) as usize;
                    let r4 = (r4n >> 1) as usize;
                    let c4 = (c4n >> 1) as usize;

                    // SAFETY: all corner coordinates were bounds-checked above,
                    // so `r3*n + c3 < n*n` and `r4*n + c4 < n*n`.
                    unsafe {
                        let i3 = *row_base.get_unchecked(r3) + c3;
                        let i4 = *row_base.get_unchecked(r4) + c4;
                        if (*grid.occupied.get_unchecked(i3) & *grid.occupied.get_unchecked(i4))
                            != 0
                        {
                            count += 1;
                        }
                    }
                }
            }
        }
    }

    count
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
