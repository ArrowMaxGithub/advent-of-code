use std::hint::assert_unchecked;

pub type Input = &'static str;
pub type Answer = u32;

pub const INPUT: &str = include_str!("../../input/year2026/day1");
pub const TEST_INPUT: &str = include_str!("../../input/year2026/test1");
pub const VALIDATION_PART_1: Answer = 186276;
pub const VALIDATION_PART_2: Answer = 193050;

pub fn part1_base(input: Input) -> Answer {
    let mut count = [(0, 0); 1000];
    input.lines().filter_map(|l| l.parse().ok()).for_each(|id| {
        count[id as usize].0 = id;
        count[id as usize].1 += 1;
    });
    count.sort_by_key(|(_k, v)| *v);

    let max = count[999].0;
    let max_1 = count[998].0;
    let max_2 = count[997].0;

    max * max_1 * max_2
}

pub fn part1_opt(input: Input) -> Answer {
    #[inline(always)]
    fn bytes_to_decimal(bytes: [u8; 4]) -> u32 {
        let mut decimal = 0;
        decimal += (bytes[0] & 0b00001111) as u32 * 100;
        decimal += (bytes[1] & 0b00001111) as u32 * 10;
        decimal += (bytes[2] & 0b00001111) as u32;
        decimal
    }

    let mut count = [0_u8; 1024];
    let ids = unsafe {
        input
            .as_bytes()
            .as_chunks_unchecked::<4>()
            .into_iter()
            .map(|c| bytes_to_decimal(*c))
    };
    let mut max_count = 0_u8;
    for id in ids {
        unsafe { assert_unchecked(id < 1024) };
        count[id as usize] += 1;
        max_count = max_count.max(count[id as usize]);
    }

    let mut bins = [None; 9];
    let mut bin_len = [0; 3];
    for (id, c) in count.into_iter().enumerate() {
        let diff = (max_count - c) as usize;
        if diff <= 2 {
            let index = (diff * 3 + bin_len[diff] % 3) as usize;
            bins[index] = Some(id as u32);
            bin_len[diff] += 1;
        }
    }

    bins.into_iter().filter_map(|b| b).take(3).product()
}

pub fn part2_base(input: Input) -> Answer {
    let mut count = [(0, 0); 1000];
    input.lines().filter_map(|l| l.parse().ok()).for_each(|id| {
        count[id as usize].0 = id;
        count[id as usize].1 += 1;
    });
    count.sort_by_key(|(_k, v)| if *v == 0 { u32::MAX } else { *v });
    count[0].0 * count[1].0 * count[2].0
}

pub fn part2_opt(input: Input) -> Answer {
    fn bytes_to_decimal(bytes: [u8; 4]) -> u32 {
        let mut decimal = 0;
        decimal += (bytes[0] & 0b00001111) as u32 * 100;
        decimal += (bytes[1] & 0b00001111) as u32 * 10;
        decimal += (bytes[2] & 0b00001111) as u32;
        decimal
    }

    let mut count = [0_u8; 1024];
    let ids = unsafe {
        input
            .as_bytes()
            .as_chunks_unchecked::<4>()
            .into_iter()
            .map(|c| bytes_to_decimal(*c))
    };
    let mut min_count = u8::MAX;
    for id in ids {
        unsafe { assert_unchecked(id < 1024) };
        count[id as usize] += 1;
        min_count = min_count.max(count[id as usize]);
    }

    let mut bins = [None; 9];
    let mut bin_len = [0; 3];
    for (id, c) in count.into_iter().enumerate() {
        if c == 0 {
            continue;
        }

        let diff = (c.saturating_sub(1)) as usize;
        if diff <= 2 {
            let index = diff * 3 + bin_len[diff] % 3;
            bins[index] = Some(id as u32);
            bin_len[diff] += 1;
        }
    }

    bins.into_iter().filter_map(|b| b).take(3).product()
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
