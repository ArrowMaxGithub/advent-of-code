pub type Input = &'static str;
pub type Answer = u32;

pub const INPUT: &str = include_str!("../../input/year2026/day2");
pub const TEST_INPUT: &str = include_str!("../../input/year2026/test2");
pub const TEST_INPUT_PART_2: &str = include_str!("../../input/year2026/test2p2");
pub const VALIDATION_PART_1: [Answer; 3] = [11, 30, 35];
pub const VALIDATION_PART_2: [Answer; 3] = [33, 55, 103];

const WAYPOINTS: &str = "roygbv";

pub fn part1(input: Input) -> Answer {
    input
        .trim()
        .chars()
        .map(|c| WAYPOINTS.chars().position(|x| x == c).unwrap())
        .fold(0, |run, index| {
            let pos = run % WAYPOINTS.len();
            let delta = if index > pos {
                index - pos
            } else {
                WAYPOINTS.len() - pos.abs_diff(index)
            };
            run + delta
        }) as u32
}

pub fn part1_opt(input: Input) -> Answer {
    part1(input)
}

pub fn part2(input: Input) -> Answer {
    let mut counts = [0; 6];
    input.trim().chars().for_each(|c| {
        let index = WAYPOINTS.chars().position(|x| x == c).unwrap();
        counts[index] += 1;
    });

    let mut run = 0;
    'outer: loop {
        let pos = run % WAYPOINTS.len();
        let mut optimal = [0, 5, 4, 3, 2, 1];
        optimal.rotate_right(pos);

        for choice in optimal {
            if counts[choice] > 0 {
                let delta = if choice > pos {
                    choice - pos
                } else {
                    WAYPOINTS.len() - pos.abs_diff(choice)
                };
                counts[choice] -= 1;
                run += delta;
                continue 'outer;
            }
        }

        break;
    }
    return run as u32;
}

pub fn part2_opt(input: Input) -> Answer {
    part2(input)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        TEST_INPUT
            .lines()
            .zip(VALIDATION_PART_1)
            .for_each(|(line, expected)| assert_eq!(part1(line), expected));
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
        TEST_INPUT_PART_2
            .lines()
            .zip(VALIDATION_PART_2)
            .for_each(|(line, expected)| assert_eq!(part2(line), expected));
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
