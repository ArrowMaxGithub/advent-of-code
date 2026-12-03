pub type Input = &'static str;
pub type Answer = u32;

pub const INPUT: &str = include_str!("../../input/year2026/day3");
pub const TEST_INPUT: &str = include_str!("../../input/year2026/test3");
pub const TEST_INPUT_PART_2: &str = include_str!("../../input/year2026/test3p2");
pub const VALIDATION_PART_1: Answer = 2;
pub const VALIDATION_PART_2: Answer = 6;

pub fn part1_base(input: Input) -> Answer {
    let dim = input.split_once('\n').unwrap().0.len();
    let string = input.replace('\n', "");
    let map = string.as_bytes();
    map.iter()
        .enumerate()
        .filter_map(|(index, &b)| (b == b'#').then(|| index))
        .fold(0, |acc, index| {
            // index is upper left hand corner of a possible square, search forward for other corners
            let x = index % dim;
            let y = index / dim;
            let mut square_count = 0;
            let rem_width = dim - x;
            let rem_height = dim - y;
            let rem_dim = rem_width.min(rem_height);
            for square_size in 1..rem_dim {
                let top_right = map[index + square_size] == b'#';
                let bot_left = map[index + square_size * dim] == b'#';
                let bot_right = map[index + square_size * dim + square_size] == b'#';

                if [top_right, bot_left, bot_right].iter().all(|&b| b) {
                    square_count += 1;
                }
            }
            acc + square_count
        })
}

pub fn part1_opt(input: Input) -> Answer {
    part1_base(input)
}

pub fn part2_base(input: Input) -> Answer {
    let dim = input.split_once('\n').unwrap().0.len();
    let string = input.replace('\n', "");
    let map = string.as_bytes();
    let trees: Vec<(usize, usize)> = map
        .iter()
        .enumerate()
        .filter_map(|(index, &b)| (b == b'#').then(|| (index % dim, index / dim)))
        .collect();

    let mut squares = 0;

    for t0 in 0..trees.len() {
        let (x0, y0) = trees[t0];
        for t1 in (t0 + 1)..trees.len() {
            let (x1, y1) = trees[t1];

            for t2 in (t1 + 1)..trees.len() {
                let (x2, y2) = trees[t2];

                for t3 in (t2 + 1)..trees.len() {
                    let (x3, y3) = trees[t3];

                    let t3_t0_distance =
                        (x3 as f32 - x0 as f32).abs() + (y3 as f32 - y0 as f32).abs();
                    let t3_t1_distance =
                        (x3 as f32 - x1 as f32).abs() + (y3 as f32 - y1 as f32).abs();
                    let t3_t2_distance =
                        (x3 as f32 - x2 as f32).abs() + (y3 as f32 - y2 as f32).abs();
                    let t2_t0_distance =
                        (x2 as f32 - x0 as f32).abs() + (y2 as f32 - y0 as f32).abs();
                    let t2_t1_distance =
                        (x2 as f32 - x1 as f32).abs() + (y2 as f32 - y1 as f32).abs();
                    let t1_t0_distance =
                        (x1 as f32 - x0 as f32).abs() + (y1 as f32 - y0 as f32).abs();

                    // diagonals must be same length:
                    if (t3_t0_distance - t2_t1_distance).abs() > 0.01 {
                        continue;
                    }

                    // all edges must be same length:
                    if (t2_t0_distance - t1_t0_distance).abs() > 0.01 {
                        continue;
                    }
                    if (t3_t2_distance - t2_t0_distance).abs() > 0.01 {
                        continue;
                    }
                    if (t3_t1_distance - t3_t2_distance).abs() > 0.01 {
                        continue;
                    }
                    if (t1_t0_distance - t3_t1_distance).abs() > 0.01 {
                        continue;
                    }

                    squares += 1;
                }
            }
        }
    }

    return squares as u32;
}

pub fn part2_opt(input: Input) -> Answer {
    let dim = input.split_once('\n').unwrap().0.len();
    let string = input.replace('\n', "");
    let map = string.as_bytes();
    let trees: Vec<(usize, usize)> = map
        .iter()
        .enumerate()
        .filter_map(|(index, &b)| (b == b'#').then(|| (index % dim, index / dim)))
        .collect();

    let mut squares = 0;

    for t0 in 0..trees.len() {
        // Upper left corner
        let (x0, y0) = trees[t0];

        for t1 in 1..trees.len() {
            // Upper right corner
            let (x1, y1) = trees[t1];
            let t1_valid = x1 > x0 && y1 >= y0;
            if !t1_valid {
                continue;
            }

            // Underflow checks
            let (dx, dy) = (x1 - x0, y1 - y0);
            if !(dy <= x0 && dy <= x1) {
                continue;
            }

            // Test lower left corner
            let (x2, y2) = (x0 - dy, y0 + dx);
            let t2 = y2 * dim + x2;
            let t2_valid = map.get(t2).is_some_and(|&b| b == b'#');

            // Test lower right corner
            let (x3, y3) = (x1 - dy, y1 + dx);
            let t3 = y3 * dim + x3;
            let t3_valid = map.get(t3).is_some_and(|&b| b == b'#');

            let valid = t1_valid && t2_valid && t3_valid;

            if valid {
                squares += 1;
            }
        }
    }

    return squares as u32;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        assert_eq!(part1_base(TEST_INPUT), VALIDATION_PART_1);
    }

    #[test]
    fn solve_part1() {
        eprintln!("Solution part 1: {}", part1_base(INPUT));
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
        eprintln!("Solution part 2: {}", part2_opt(INPUT));
    }

    #[test]
    fn equivalence_part2() {
        assert_eq!(part2_base(INPUT), part2_opt(INPUT));
    }
}
