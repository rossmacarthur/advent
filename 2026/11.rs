use std::ops::Bound::{Excluded, Unbounded};
use std::ops::{Bound, RangeBounds};
use std::range::RangeInclusive;

use advent::prelude::*;

fn parse_input(input: &str) -> Vec<Instr> {
    input
        .lines()
        .map(|line| {
            let tokens: Vec<_> = line.split_whitespace().collect();
            let (assignment, condition) = tokens.split_at(5);
            let (sign, offset) = match assignment {
                ["acc", "=", "acc", "+", n] => (1, n.parse().unwrap()),
                ["acc", "=", n, "-", "acc"] => (-1, n.parse().unwrap()),
                _ => unreachable!(),
            };
            let condition = match condition {
                [] => (Unbounded, Unbounded),
                ["if", "acc", "<", n] => (Unbounded, Excluded(n.parse().unwrap())),
                ["if", "acc", ">", n] => (Excluded(n.parse().unwrap()), Unbounded),
                _ => unreachable!(),
            };
            Instr {
                sign,
                offset,
                condition,
            }
        })
        .collect()
}

fn default_input() -> Vec<Instr> {
    parse_input(include_input!(2026 / 11))
}

#[derive(Clone, Debug)]
struct Instr {
    sign: i64,
    offset: i64,
    condition: (Bound<i64>, Bound<i64>),
}

type Range = RangeInclusive<i64>;

fn range(start: i64, last: i64) -> Range {
    Range { start, last }
}

fn part1(program: Vec<Instr>) -> i64 {
    let mut acc = 2026;
    for instr in program {
        if instr.condition.contains(&acc) {
            acc = instr.sign * acc + instr.offset;
        }
    }
    acc
}

fn part2(program: Vec<Instr>) -> i64 {
    let mut ranges = vec![range(2026, 2026)];
    for instr in program.into_iter().rev() {
        ranges = ranges
            .into_iter()
            .flat_map(|r| {
                let inv = |x| instr.sign * (x - instr.offset);
                let (lo, hi) = (inv(r.start), inv(r.last));
                let (lo, hi) = (min(lo, hi), max(lo, hi)); // normalize the range

                match instr.condition {
                    (Unbounded, Unbounded) => Either::Left([
                        range(lo, hi), // always executed
                    ]),
                    (Unbounded, Excluded(n)) => Either::Right([
                        range(lo, min(hi, n - 1)),      // executed: acc < n
                        range(max(r.start, n), r.last), // skipped:  acc >= n
                    ]),
                    (Excluded(n), Unbounded) => Either::Right([
                        range(max(lo, n + 1), hi),      // executed: acc > n
                        range(r.start, min(r.last, n)), // skipped:  acc <= n
                    ]),
                    _ => unreachable!(),
                }
                .into_iter()
            })
            .filter(|r| !r.is_empty())
            .collect();

        ranges.sort_unstable_by_key(|r| r.start);
        ranges.dedup_by(|next, prev| {
            if prev.last + 1 >= next.start {
                prev.last = next.last;
                return true;
            }
            false
        });
    }
    ranges.into_iter().map(|r| r.last - r.start + 1).sum()
}

fn main() {
    let solution = advent::new(default_input).part(part1).part(part2).build();
    solution.cli()
}

#[test]
fn default() {
    let input = default_input();
    assert_eq!(part1(input.clone()), 1475537180);
    assert_eq!(part2(input), 126348086870458);
}

#[test]
fn example() {
    let input = parse_input(
        "\
acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359",
    );
    assert_eq!(part1(input.clone()), 3545);
    assert_eq!(part2(input), 40);
}
