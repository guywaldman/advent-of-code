use std::{collections::HashMap, sync::LazyLock};

use aoc_common::{Part, read_args};

const PATTERN: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];
static COMMANDS: LazyLock<HashMap<char, usize>> = LazyLock::new(|| PATTERN.iter().enumerate().map(|(i, &c)| (c, i)).collect());

fn solve_part_1(input: &str) -> String {
    ['r']
        .iter()
        .chain(input.chars().collect::<Vec<_>>().iter())
        .collect::<Vec<_>>()
        .windows(2)
        .map(|pair| dist_to(*pair[0], *pair[1]))
        .sum::<usize>()
        .to_string()
}

// TODO: Reimplement as greedy search algo (likely a more elegant solution)
fn solve_part_2(input: &str) -> String {
    let cmds: Vec<_> = input.chars().collect();
    let mut cmds_counter = cmds.iter().fold(HashMap::new(), |mut counts, cmd| {
        *counts.entry(cmd).or_insert(0usize) += 1;
        counts
    });

    let mut curr = PATTERN[0];
    let mut sum = 0;

    for _ in cmds.iter() {
        let candidate_dists: HashMap<&char, usize> = cmds_counter
            .iter()
            .filter(|(_, count)| **count > 0)
            .map(|(&candidate, _)| (candidate, dist_to(curr, *candidate)))
            .collect();
        let (best_cmd, best_dist) = candidate_dists.iter().max_by_key(|&(_, dist)| dist).unwrap();
        *cmds_counter.get_mut(best_cmd).unwrap() -= 1;
        sum += best_dist;
        curr = **best_cmd;
    }

    sum.to_string()
}

fn dist_to(curr: char, cmd: char) -> usize {
    let curr_pos = *COMMANDS.get(&curr).unwrap();
    let next_pos = *COMMANDS.get(&cmd).unwrap();
    if next_pos == curr_pos {
        PATTERN.len()
    } else {
        (next_pos as isize - curr_pos as isize)
            .rem_euclid(PATTERN.len() as isize)
            .try_into()
            .unwrap()
    }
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
        let expected = "16";
        assert_eq!(solve_part_1(input), expected);
    }

    #[test]
    fn test_part1_real() {
        let input = include_str!("../inputs/input.txt");
        let expected = "3582";
        assert_eq!(solve_part_1(input), expected);
    }

    #[test]
    fn test_solve_part_2_sample() {
        let samples = [("rybryb", 32), ("vrvbvg", 33), ("groovyyoyo", 55), ("roygbvroygbvroygbv", 103)];
        for (input, expected) in samples {
            assert_eq!(solve_part_2(input), expected.to_string(), "input: {input}");
        }
    }

    #[test]
    fn test_solve_part_2_real() {
        let input = include_str!("../inputs/input.txt");
        let expected = "5695";
        assert_eq!(solve_part_2(input), expected);
    }
}
