use std::hint::unreachable_unchecked;

pub type Input = &'static str;
pub type Answer = u32;

pub const INPUT: &str = include_str!("../../input/year2026/day2");
pub const TEST_INPUT: &str = include_str!("../../input/year2026/test2");
pub const TEST_INPUT_PART_2: &str = include_str!("../../input/year2026/test2p2");
pub const VALIDATION_PART_1: [Answer; 3] = [11, 30, 35];
pub const VALIDATION_PART_2: [Answer; 3] = [33, 55, 103];

const WAYPOINTS: &str = "roygbv";

pub fn part1_base(input: Input) -> Answer {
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
    const fn byte_to_index(b: u8) -> usize {
        match b {
            b'r' => 0,
            b'o' => 1,
            b'y' => 2,
            b'g' => 3,
            b'b' => 4,
            b'v' => 5,
            _ => unsafe { unreachable_unchecked() },
        }
    }

    let mut run = 0;
    let mut prev = 0;
    let bytes = input.trim_end().as_bytes();
    for b in bytes {
        let current = byte_to_index(*b);
        let delta = if current > prev {
            current - prev
        } else {
            WAYPOINTS.len() - prev.abs_diff(current)
        };
        run += delta;
        prev = current;
    }
    return run as u32;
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
    let bytes = input.as_bytes();
    let back_cost = [(b'o', 5), (b'y', 4), (b'g', 3), (b'b', 2), (b'v', 1)]
        .iter()
        .find_map(|(b, delta)| bytes.contains(b).then(|| delta))
        .unwrap();

    let run = (bytes.len() - 1) * 6 - *back_cost;

    return run as u32;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::println;

    #[test]
    fn test_part1() {
        TEST_INPUT
            .lines()
            .zip(VALIDATION_PART_1)
            .for_each(|(line, expected)| assert_eq!(part1_base(line), expected));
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
        TEST_INPUT_PART_2
            .split_inclusive('\n')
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
