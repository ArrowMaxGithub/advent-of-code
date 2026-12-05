use criterion::{Criterion, criterion_group, criterion_main};
use std::hint::black_box;

fn y2026d1p1(c: &mut Criterion) {
    use advent_of_code::year2026::day1::*;
    let mut group = c.benchmark_group("y2026d1p1");
    group.bench_function("base", |b| b.iter(|| part1_base(black_box(INPUT))));
    group.bench_function("opt", |b| b.iter(|| part1_opt(black_box(INPUT))));
    group.finish();
}

fn y2026d1p2(c: &mut Criterion) {
    use advent_of_code::year2026::day1::*;
    let mut group = c.benchmark_group("y2026d1p2");
    group.bench_function("base", |b| b.iter(|| part2_base(black_box(INPUT))));
    group.bench_function("opt", |b| b.iter(|| part2_opt(black_box(INPUT))));
    group.finish();
}

fn y2026d2p1(c: &mut Criterion) {
    use advent_of_code::year2026::day2::*;
    let mut group = c.benchmark_group("y2026d2p1");
    group.bench_function("base", |b| b.iter(|| part1_base(black_box(INPUT))));
    group.bench_function("opt", |b| b.iter(|| part1_opt(black_box(INPUT))));
    group.finish();
}

fn y2026d2p2(c: &mut Criterion) {
    use advent_of_code::year2026::day2::*;
    let mut group = c.benchmark_group("y2026d2p2");
    group.bench_function("base", |b| b.iter(|| part2(black_box(INPUT))));
    group.bench_function("opt", |b| b.iter(|| part2_opt(black_box(INPUT))));
    group.finish();
}

fn y2026d3p1(c: &mut Criterion) {
    use advent_of_code::year2026::day3::*;
    let mut group = c.benchmark_group("y2026d3p1");
    group.bench_function("base", |b| b.iter(|| part1_base(black_box(INPUT))));
    group.bench_function("opt", |b| b.iter(|| part1_opt(black_box(INPUT))));
    group.finish();
}

fn y2026d3p2(c: &mut Criterion) {
    use advent_of_code::year2026::day3::*;
    let mut group = c.benchmark_group("y2026d3p2");
    group.bench_function("base", |b| b.iter(|| part2_base(black_box(INPUT))));
    group.bench_function("opt", |b| b.iter(|| part2_opt(black_box(INPUT))));
    group.finish();
}

fn y2026d4p1(c: &mut Criterion) {
    use advent_of_code::year2026::day4::*;
    let mut group = c.benchmark_group("y2026d4p1");
    group.bench_function("base", |b| b.iter(|| part1_base(black_box(INPUT))));
    group.bench_function("opt", |b| b.iter(|| part1_opt(black_box(INPUT))));
    group.finish();
}

fn y2026d4p2(c: &mut Criterion) {
    use advent_of_code::year2026::day4::*;
    let mut group = c.benchmark_group("y2026d4p2");
    group.bench_function("base", |b| b.iter(|| part2_base(black_box(INPUT))));
    group.bench_function("opt", |b| b.iter(|| part2_opt(black_box(INPUT))));
    group.finish();
}

fn y2026d5p1(c: &mut Criterion) {
    use advent_of_code::year2026::day5::*;
    let mut group = c.benchmark_group("y2026d5p1");
    group.bench_function("base", |b| b.iter(|| part1_base(black_box(INPUT))));
    group.bench_function("opt", |b| b.iter(|| part1_opt(black_box(INPUT))));
    group.finish();
}

fn y2026d5p2(c: &mut Criterion) {
    use advent_of_code::year2026::day5::*;
    let mut group = c.benchmark_group("y2026d5p2");
    group.bench_function("base", |b| b.iter(|| part2_base(black_box(INPUT))));
    group.bench_function("opt", |b| b.iter(|| part2_opt(black_box(INPUT))));
    group.finish();
}

criterion_group!(
    benches, y2026d1p1, y2026d1p2, y2026d2p1, y2026d2p2, y2026d3p1, y2026d3p2, y2026d4p1,
    y2026d4p2, y2026d5p1, y2026d5p2
);
criterion_main!(benches);
