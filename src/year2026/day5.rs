use crate::println;

use std::collections::HashSet;

pub type Input = &'static str;
pub type Answer = u32;

pub const INPUT: &str = include_str!("../../input/year2026/day5");
pub const TEST_INPUT: &str = include_str!("../../input/year2026/test5");
pub const VALIDATION_PART_1: Answer = 4268;
pub const VALIDATION_PART_2: Answer = 35332647;

fn append(number: u32, value: u32) -> u32 {
    let result = number * 10 + value;
    println!("{number}: APPEND {value} = {result}");
    result
}

fn backspace(number: u32) -> u32 {
    let result = number / 10;
    println!("{number}: BACK = {result}");
    result
}

fn multiply(number: u32, value: u32) -> u32 {
    let result = number * value;
    println!("{number}: MULTIPLY {value} = {result}");
    result
}

fn divide(number: u32, value: u32) -> u32 {
    let result = number / value;
    println!("{number}: DIVIDE {value} = {result}");
    result
}

fn replace(number: u32, from: u32, to: u32) -> u32 {
    let digits = number.checked_ilog10().unwrap_or_default() + 1;
    let mut result = 0;
    for i in (0..digits).rev() {
        result *= 10;
        let src = (number / 10_u32.pow(i)) % 10;
        if src == from {
            result += to;
        } else {
            result += src;
        }
    }

    println!("{number}: REPLACE {from} {to} = {result}");
    result
}

fn octal(number: u32) -> u32 {
    let digits = number.checked_ilog(8).unwrap_or_default() + 1;
    let mut result = 0;
    for i in (0..digits).rev() {
        result *= 10;
        let oct = (number / 8_u32.pow(i)) % 8;
        result += oct;
    }

    println!("{number}: OCTAL = {result}");
    result
}

fn parse_operations(input: Input) -> Vec<Box<dyn Fn(u32) -> u32>> {
    println!("Operations:");
    input
        .split_whitespace()
        .map(|op| {
            let mut digits = op.chars().filter_map(|c| c.to_digit(10).map(|d| d as u32));

            if op.contains("oct") {
                println!("OCTAL");
                Box::new(move |number| octal(number)) as _
            } else if op.contains("bksp") {
                println!("BACK");
                Box::new(move |number| backspace(number)) as _
            } else if op.contains("->") {
                let digit_0 = digits.next().unwrap();
                let digit_1 = digits.next().unwrap();
                println!("REPLACE {digit_0} {digit_1}");
                Box::new(move |number| replace(number, digit_0, digit_1)) as _
            } else if op.contains("/") {
                let digit_0 = digits.next().unwrap();
                println!("DIVIDE {digit_0}");
                Box::new(move |number| divide(number, digit_0)) as _
            } else if op.contains("*") {
                let digit_0 = digits.next().unwrap();
                println!("MULTIPLY {digit_0}");
                Box::new(move |number| multiply(number, digit_0)) as _
            } else {
                let digit_0 = digits.next().unwrap();
                println!("APPEND {digit_0}");
                Box::new(move |number| append(number, digit_0)) as _
            }
        })
        .collect()
}

fn recurse(
    set: &mut HashSet<u32>,
    operations: &[Box<dyn Fn(u32) -> u32>],
    number: u32,
    depth: u32,
    max_depth: u32,
) {
    println!("Recursion depth: {depth}");
    operations.iter().for_each(|op| {
        let result = (op)(number);
        set.insert(result);
        if depth + 1 < max_depth {
            recurse(set, operations, result, depth + 1, max_depth)
        }
    })
}

fn recurse_unbounded(
    set: &mut HashSet<u32>,
    operations: &[Box<dyn Fn(u32) -> u32>],
    number: u32,
    depth: u32,
) -> bool {
    println!("Recursion depth: {depth}");
    operations.iter().any(|op| {
        let result = (op)(number);
        let overflow = result > 9999;
        let continue_recursion = if overflow { false } else { set.insert(result) };
        continue_recursion && recurse_unbounded(set, operations, result, depth + 1)
    })
}

pub fn part1_base(input: Input) -> Answer {
    let operations = parse_operations(input);
    let mut set = HashSet::new();
    recurse(&mut set, &operations, 0, 0, 3);
    set.into_iter().sum()
}

pub fn part1_opt(input: Input) -> Answer {
    part1_base(input)
}

pub fn part2_base(input: Input) -> Answer {
    let operations = parse_operations(input);
    let mut set = HashSet::new();
    recurse_unbounded(&mut set, &operations, 0, 0);
    set.into_iter().sum()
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
