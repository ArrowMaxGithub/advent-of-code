pub type Input = &'static str;
pub type Answer = u32;

pub const INPUT: &str = include_str!("../../input/year2026/day1");
pub const VALIDATION_PART_1: Answer = 186276;
pub const VALIDATION_PART_2: Answer = 193050;

pub fn part1(input: Input) -> Answer {
    let mut count = [(0, 0); 1000];
    input.lines()
        .filter_map(|l| l.parse::<u32>().ok())
        .for_each(|id|{
            count[id as usize].0 = id;
            count[id as usize].1 += 1;
        });
    count.sort_by_key(|(_k, v)| *v);
    count[999].0 * count[998].0 * count[997].0 
}

pub fn part1_opt(input: Input) -> Answer {
    part1(input)
}

pub fn part2(input: Input) -> Answer {
    let mut count = [(0, 0); 1000];
    input.lines()
        .filter_map(|l| l.parse::<u32>().ok())
        .for_each(|id|{
            count[id as usize].0 = id;
            count[id as usize].1 += 1;
        });
    count.sort_by_key(|(_k, v)| if *v == 0 {u32::MAX} else {*v});
    count[0].0 * count[1].0 * count[2].0 
}

pub fn part2_opt(input: Input) -> Answer {
    part2(input)
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_INPUT: Input = r"
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76

    ";

    #[test]
    fn test_part1() {
        assert_eq!(part1(TEST_INPUT), VALIDATION_PART_1);
    }

    #[test]
    fn solve_part1() {
        println!("Solution part 1: {}", part1(INPUT));
    }

    #[test]
    fn equivalence_part1() {
        assert_eq!(part1(INPUT), part1_opt(INPUT));
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(TEST_INPUT), VALIDATION_PART_2);
    }

    #[test]
    fn solve_part2() {
        println!("Solution part 2: {}", part2(INPUT));
    }

    #[test]
    fn equivalence_part2() {
        assert_eq!(part2(INPUT), part2_opt(INPUT));
    }
}