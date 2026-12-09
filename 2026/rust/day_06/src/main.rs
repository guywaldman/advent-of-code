use aoc_common::{Part, read_args};
use day_06::LightGraph;

fn solve_part_1(input: &str) -> String {
    let graph = LightGraph::from(input);
    graph.root().unwrap().to_string()
}

fn solve_part_2(input: &str) -> String {
    let graph = LightGraph::from(input);
    let target_coords = graph.coords(&[(1, (47, 30)), (2, (29, 59)), (3, (56, 35))], 2026).unwrap();
    format!("{},{}", target_coords.0, target_coords.1)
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
        let input = "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";
        assert_eq!(solve_part_1(input), "6");
    }

    #[test]
    fn test_part1_real() {
        let input = include_str!("../inputs/input.txt");
        let expected = "1676";
        assert_eq!(solve_part_1(input), expected);
    }

    #[test]
    fn test_solve_part_2_sample() {
        let input = "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";
        let graph = LightGraph::from(input);
        let target_coords = graph.coords(&[(1u32, (11, 20)), (2u32, (10, 22)), (3u32, (12, 20))], 7).unwrap();

        assert_eq!(target_coords, (12, 22));
    }

    #[test]
    fn test_solve_part_2_real() {
        let input = include_str!("../inputs/input.txt");
        let expected = "38,52";
        assert_eq!(solve_part_2(input), expected);
    }
}
