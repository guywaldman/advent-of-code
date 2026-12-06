use std::collections::HashSet;

use aoc_common::{Part, read_args};
use day_05::{Button, MicrowaveDisplay};
use itertools::{Itertools, repeat_n};

fn solve_part_1(input: &str) -> String {
    let buttons: Vec<_> = input.split_ascii_whitespace().map(Button::from).collect();
    let mut nums: HashSet<usize> = Default::default();

    for buttons_count in 1..=3 {
        for buttons_comb in repeat_n(buttons.iter(), buttons_count).multi_cartesian_product() {
            let mut display = MicrowaveDisplay::default();
            for button in &buttons_comb {
                display.apply(button);
            }
            nums.insert(display.display());
        }
    }

    nums.iter().sum::<usize>().to_string()
}

fn solve_part_2(input: &str) -> String {
    let buttons: Vec<_> = input.split_ascii_whitespace().map(Button::from).collect();
    let mut seen = [false; 10_000];

    // DFS
    let mut to_visit = vec![MicrowaveDisplay::default()];
    while let Some(node) = to_visit.pop() {
        for button in &buttons {
            let mut new = node.clone();
            new.apply(button);
            let new_num = new.display();
            if new_num >= 10_000 {
                continue;
            }
            if !seen[new_num] {
                seen[new_num] = true;
                to_visit.push(new);
            }
        }
    }

    seen.iter()
        .enumerate()
        .filter_map(|(i, seen)| (*seen).then_some(i))
        .sum::<usize>()
        .to_string()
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
        assert_eq!(solve_part_1("[9] [*9] [/2] [1->9] [oct] [bksp]"), "4268");
    }

    #[test]
    fn test_part1_real() {
        let input = include_str!("../inputs/input.txt");
        let expected = "17893";
        assert_eq!(solve_part_1(input), expected);
    }

    #[test]
    fn test_solve_part_2_sample() {
        assert_eq!(solve_part_2("[9] [*9] [/2] [1->9] [oct] [bksp]"), "35332647");
    }

    #[test]
    fn test_solve_part_2_real() {
        let input = include_str!("../inputs/input.txt");
        let expected = "TODO";
        assert_eq!(solve_part_2(input), expected);
    }
}
