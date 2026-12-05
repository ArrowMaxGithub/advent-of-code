use crate::println;

pub type Input = &'static str;
pub type Answer = u32;

pub const INPUT: &str = include_str!("../../input/year2026/day0");
pub const TEST_INPUT: &str = include_str!("../../input/year2026/test0");
pub const VALIDATION_PART_1: Answer = 42;
pub const VALIDATION_PART_2: Answer = 42;

pub fn part1_base(input: Input) -> Answer {
    todo!()
}

pub fn part1_opt(input: Input) -> Answer {
    part1_base(input)
}

pub fn part2_base(input: Input) -> Answer {
    todo!()
}

pub fn part2_opt(input: Input) -> Answer {
    part2_base(input)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::println;

    #[test]
    fn test_part1() {
        assert_eq!(part1_base(TEST_INPUT), VALIDATION_PART_1);
    }

    #[test]
    fn solve_part1() {
        println!("Solution part 1: {}", part1_base(INPUT));
    }

    #[test]
    fn equivalence_part1() {
        assert_eq!(part1_base(INPUT), part1_opt(INPUT));
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2_base(TEST_INPUT), VALIDATION_PART_2);
    }

    #[test]
    fn solve_part2() {
        println!("Solution part 2: {}", part2_base(INPUT));
    }

    #[test]
    fn equivalence_part2() {
        assert_eq!(part2_base(INPUT), part2_opt(INPUT));
    }
}
