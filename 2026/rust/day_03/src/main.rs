use core::fmt;
use std::collections::{HashMap, HashSet};

use aoc_common::{Part, read_args};
use itertools::Itertools;

#[derive(Debug, Clone, Copy, PartialEq)]
enum GridCell {
    Full,
    Empty,
}

type Pos = (u32, u32);

impl From<char> for GridCell {
    fn from(c: char) -> Self {
        match c {
            '#' => Self::Full,
            _ => Self::Empty,
        }
    }
}

#[derive(Debug)]
struct Grid {
    cells: HashSet<Pos>,
    rows: u32,
    cols: u32,
}

impl Grid {
    fn parse(input: &str) -> Self {
        let grid: Vec<Vec<_>> = input
            .lines()
            .enumerate()
            .map(|(r, line)| {
                line.chars()
                    .map(GridCell::from)
                    .enumerate()
                    .map(|(c, cell)| ((r as u32, c as u32), cell))
                    .collect()
            })
            .collect();
        let (rows, cols) = (grid.len() as u32, grid[0].len() as u32);
        let cells = grid
            .into_iter()
            .flatten()
            .filter_map(|(pos, cell)| (cell == GridCell::Full).then_some(pos))
            .collect();
        Self { cells, rows, cols }
    }
}

fn solve_part_1(input: &str) -> String {
    let Grid { cells, rows, cols } = Grid::parse(input);

    let mut sum = 0;
    for &(r, c) in &cells {
        for i in 1..=(rows - r).min(cols - c) {
            let (top_left, top_right, bottom_right, bottom_left) = ((r, c), (r, c + i), (r + i, c + i), (r + i, c));
            if [top_left, top_right, bottom_right, bottom_left]
                .iter()
                .all(|&pos| cells.contains(&pos))
            {
                sum += 1;
            }
        }
    }

    sum.to_string()
}

fn solve_part_2(input: &str) -> String {
    let Grid { cells, .. } = Grid::parse(input);

    let mut sum = 0;

    for &(r, c) in &cells {
        for &(u, v) in &cells {
            let (dr, dc) = (u as i32 - r as i32, v as i32 - c as i32);

            if dr < 0 || dc <= 0 {
                continue;
            }

            let p3 = (r + dc as u32, (c as i32 - dr) as u32);
            let p4 = (u + dc as u32, (v as i32 - dr) as u32);

            if cells.contains(&p3) && cells.contains(&p4) {
                sum += 1;
            }
        }
    }

    sum.to_string()
}

fn main() {
    let (part, input) = read_args();
    match part {
        Part::Part1 => println!("{}", solve_part_1(&input)),
        Part::Part2 => println!("{}", solve_part_2(&input)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1_sample() {
        let cases = [
            (
                "#...#
.....
.....
.....
#...#
",
                1,
            ),
            (
                ".#..#
.....
.....
.#..#
.....",
                1,
            ),
            (
                ".....
.....
.##..
.##..
.....",
                1,
            ),
            (
                "#.###
.##.#
##.##
.#.#.
.##.#",
                1,
            ),
            (
                "#..#
.##.
.##.
#..#",
                2,
            ),
            (
                "#...#
.....
..#.#
.....
#.#.#",
                2,
            ),
            (
                "#...#..
.......
..#...#
.......
#...#..
.......
..#...#",
                2,
            ),
            (
                ".##..
.##.#
.....
#.##.
..##.",
                2,
            ),
            (
                "#.#.#
.....
#.#.#
.....
#.#.#",
                5,
            ),
            (
                "#####
#####
#####
#####
#####",
                30,
            ),
        ];
        for (input, expected) in cases {
            assert_eq!(
                solve_part_1(input.trim()),
                expected.to_string(),
                "input: {input} (expected {expected} square/s)"
            );
        }
    }

    #[test]
    fn test_part1_real() {
        let input = include_str!("../inputs/input.txt");
        let expected = "309";
        assert_eq!(solve_part_1(input), expected);
    }

    #[test]
    fn test_solve_part_2_sample() {
        let unrotated_cases = [
            (
                "#...#
.....
.....
.....
#...#
",
                1,
            ),
            (
                ".#..#
.....
.....
.#..#
.....",
                1,
            ),
            (
                ".....
.....
.##..
.##..
.....",
                1,
            ),
            (
                "#.###
.##.#
##.##
.#.#.
.##.#",
                5,
            ),
            (
                "#######
#######
#######
#######
#######
#######
#######",
                196,
            ),
        ];
        for (input, expected) in unrotated_cases {
            assert_eq!(
                solve_part_2(input.trim()),
                expected.to_string(),
                "input: {input} (expected {expected} square/s)"
            );
        }
    }

    #[test]
    fn test_solve_part_2_real() {
        let input = include_str!("../inputs/input.txt");
        let expected = "8765";
        assert_eq!(solve_part_2(input), expected);
    }
}
