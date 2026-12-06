use aoc_common::{Part, read_args};
use itertools::Itertools;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum BarcodePart {
    Color(Color),
    Unknown,
}

impl From<char> for Color {
    fn from(value: char) -> Self {
        match value {
            'r' => Self::Red,
            'o' => Self::Orange,
            'y' => Self::Yellow,
            'g' => Self::Green,
            'b' => Self::Blue,
            'v' => Self::Violet,
            _ => panic!("unknown color: {value}"),
        }
    }
}

impl From<char> for BarcodePart {
    fn from(value: char) -> Self {
        match value {
            '?' => Self::Unknown,
            color => Self::Color(Color::from(color)),
        }
    }
}

#[derive(Debug)]
struct Barcode {
    parts: Vec<BarcodePart>,
}

impl Barcode {
    fn shortest_pattern_len(&self) -> usize {
        let parts = self.parts.clone();

        // Attempt every possible pattern length in order
        (1..=parts.len()).find(|&len| self.pattern_matches(len)).unwrap_or(0)
    }

    fn pattern_matches(&self, len: usize) -> bool {
        let mut pattern = vec![BarcodePart::Unknown; len];

        // For every index in the barcode, check whether it matches the pattern at that position.
        for (i, &c) in self.parts.iter().enumerate() {
            if c == BarcodePart::Unknown {
                continue;
            }

            let p = &mut pattern[i % len];
            if *p != BarcodePart::Unknown && *p != c {
                return false;
            }

            *p = c;
        }

        true
    }
}

impl From<&str> for Barcode {
    fn from(value: &str) -> Self {
        Self {
            parts: value.chars().map(BarcodePart::from).collect(),
        }
    }
}

fn solve_part_1(input: &str) -> String {
    input
        .lines()
        .map(|line| Barcode::from(line).shortest_pattern_len())
        .sum::<usize>()
        .to_string()
}

fn solve_part_2(input: &str) -> String {
    solve_part_1(&input.lines().join(""))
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
        assert_eq!(Barcode::from("??b?").shortest_pattern_len(), 1);
        assert_eq!(Barcode::from("??b?").shortest_pattern_len(), 1);

        // Samples
        assert_eq!(Barcode::from("rgb").shortest_pattern_len(), 3);
        assert_eq!(Barcode::from("rgb").shortest_pattern_len(), 3);
        assert_eq!(Barcode::from("?rv").shortest_pattern_len(), 2);
        assert_eq!(Barcode::from("o??v???y").shortest_pattern_len(), 5);
    }

    #[test]
    fn test_part1_real() {
        let input = include_str!("../inputs/input.txt");
        let expected = "7990";
        assert_eq!(solve_part_1(input), expected);
    }

    #[test]
    fn test_solve_part_2_sample() {
        assert_eq!(
            Barcode::from("rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r").shortest_pattern_len(),
            16
        );
    }

    #[test]
    fn test_solve_part_2_real() {
        let input = include_str!("../inputs/input.txt");
        let expected = "1729";
        assert_eq!(solve_part_2(input), expected);
    }
}
