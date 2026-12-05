use crate::println;

pub type Input = &'static str;
pub type Answer = u32;

pub const INPUT: &str = include_str!("../../input/year2026/day4");
pub const TEST_INPUT: &str = include_str!("../../input/year2026/test4");
pub const TEST_INPUT_PART_2: &str = include_str!("../../input/year2026/test4p2");
pub const VALIDATION_PART_1: Answer = 16;
pub const VALIDATION_PART_2: Answer = 16;

fn fill_blanks(fixed: &str) -> (u32, String) {
    // o??????y => test o? => y found => set ? = y => complete match => oy repeat
    // o?y => ory no repeat
    // o??v???y:
    //      test o? => v found => set ? = v => fails to match => orgvrgvy no repeat
    //      test o?? => fails on o != v
    //      test o??v => fails on v != y
    // bg?v => bgov no repeat
    // bg???v => bgv repeat

    let mut cost = fixed.len();
    let mut filled = fixed.to_string();

    'outer: for repeat_len in 1..fixed.len() {
        let (pattern, rest) = fixed.split_at(repeat_len);
        println!("Testing pattern: {pattern} on {rest}");
        let mut bytes = pattern.to_string().into_bytes();
        for (i, c) in rest.char_indices() {
            let pi = i % bytes.len();
            let p = &mut bytes[pi];
            if c == '?' || c as u8 == *p {
                println!("Pattern match: {c}");
            } else if *p == b'?' {
                *p = c as u8;
                println!("Wildcard match: {c} at {pi}");
                println!("New pattern: {}", str::from_utf8(&bytes).unwrap());
            } else {
                println!("Failed on char {c}",);
                continue 'outer; // Continue with next possible pattern
            }
        }
        cost = repeat_len;
        filled = String::from_utf8(bytes).unwrap();
        break;
    }
    return (cost as u32, filled);
}

pub fn part1_base(input: Input) -> Answer {
    input.lines().fold(0, |sum, line| {
        println!("Next line: {line}");
        let fixed = line.trim_matches('?'); // Leading or trailing ? don't matter
        let (cost, filled) = fill_blanks(fixed);
        let cost = cost.max(1); // All-? lines still cost 1
        println!("{line} => {filled} with cost {cost}\n");
        sum + cost
    })
}

pub fn part1_opt(input: Input) -> Answer {
    part1_base(input)
}

pub fn part2_base(input: Input) -> Answer {
    let line = input.replace('\n', "");
    let fixed = line.trim_matches('?'); // Leading or trailing ? don't matter
    let (cost, filled) = fill_blanks(fixed);
    let cost = cost.max(1); // All-? lines still cost 1
    println!("{line} => {filled} with cost {cost}\n");
    cost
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
        assert_eq!(part2_base(TEST_INPUT_PART_2), VALIDATION_PART_2);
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
