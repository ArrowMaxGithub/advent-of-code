use advent_of_code::year2026::day1::*;
use criterion::{Criterion, criterion_group, criterion_main};
use std::hint::black_box;

fn bench_part1(c: &mut Criterion) {
    let mut group = c.benchmark_group("p1");
    group.bench_function("y2026d1p1_baseline", |b| b.iter(|| part1(black_box(INPUT))));
    group.bench_function("y2026d1p1_optimize", |b| b.iter(|| part1_opt(black_box(INPUT))));
    group.finish();
}

fn bench_part2(c: &mut Criterion) {
    let mut group = c.benchmark_group("p2");
    group.bench_function("y2026d1p2_baseline", |b| b.iter(|| part2(black_box(INPUT))));
    group.bench_function("y2026d1p2_optimize", |b| b.iter(|| part2_opt(black_box(INPUT))));
    group.finish();
}

criterion_group!(benches, bench_part1, bench_part2);
criterion_main!(benches);