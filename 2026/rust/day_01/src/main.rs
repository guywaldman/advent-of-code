use std::{cmp::Reverse, collections::HashMap};

use aoc_common::{Part, read_args};

fn solve_part_1(input: &str) -> String {
    let ids = input.lines().map(|s| s.parse::<usize>().unwrap());
    let mut count_per_id: HashMap<usize, usize> = HashMap::new();
    for id in ids {
        *count_per_id.entry(id).or_insert(0) += 1;
    }
    let mut counts: Vec<_> = count_per_id.into_iter().collect();
    counts.sort_by_key(|&(_, count)| Reverse(count));
    counts.iter().take(3).map(|&(id, _)| id).reduce(|a, b| a * b).unwrap().to_string()
}

fn solve_part_2(input: &str) -> String {
    let ids = input.lines().map(|s| s.parse::<usize>().unwrap());
    let mut count_per_id: HashMap<usize, usize> = HashMap::new();
    for id in ids {
        *count_per_id.entry(id).or_insert(0) += 1;
    }
    let mut counts: Vec<_> = count_per_id.into_iter().collect();
    counts.sort_by_key(|&(_, count)| count);
    counts.iter().take(3).map(|&(id, _)| id).reduce(|a, b| a * b).unwrap().to_string()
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
        let input = include_str!("../inputs/sample.txt");
        let expected = "186276";
        assert_eq!(solve_part_1(input), expected);
    }

    #[test]
    fn test_part1_real() {
        let input = include_str!("../inputs/input.txt");
        let expected = "50516100";
        assert_eq!(solve_part_1(input), expected);
    }

    #[test]
    fn test_solve_part_2_sample() {
        let input = include_str!("../inputs/sample.txt");
        let expected = "193050";
        assert_eq!(solve_part_2(input), expected);
    }

    #[test]
    fn test_solve_part_2_real() {
        let input = include_str!("../inputs/input.txt");
        let expected = "8765";
        assert_eq!(solve_part_2(input), expected);
    }
}
