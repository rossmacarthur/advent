#![allow(clippy::needless_range_loop)]

use advent::prelude::*;

fn parse_input<'a>(input: &'a str) -> Password<'a> {
    let mut it = input.lines();
    let mut next = move || it.next().unwrap().split_once(": ").unwrap().1;
    let seed = next();
    let start = next().parse::<usize>().unwrap() - 1;
    let len = next().parse().unwrap();
    Password { seed, start, len }
}

fn default_input() -> Password<'static> {
    parse_input(include_input!(2026 / 08))
}

#[derive(Clone)]
struct Password<'a> {
    seed: &'a str,
    start: usize,
    len: usize,
}

// Every character appended to the string is a copy of an earlier character.
// Therefore, given any index `n` we can work backwards to find the
// corresponding index in the original seed.
//
// Because the size of each chunk grows linearly the starting "index" of each
// appended chunk is a triangular number. Which has the form:
//
//   t = r*(r+1) / 2
//
fn solve(input: Password<'static>, dstart: usize) -> String {
    let Password { seed, start, len } = input;
    let seed = seed.as_bytes();
    let l = seed.len();
    let start = start + dstart;
    let mut pass = Vec::new();
    for mut n in start..start + len {
        // Find the previously copied character until we end up with an index
        // `n` that exists inside our seed
        while n >= l {
            // The triangular pattern starts after the seed, so we must remove
            // the seed length first
            let x = n - l;
            // Find which "triangle" row contains the index
            let r = ((8 * x + 1).isqrt() - 1) / 2;
            // Find where the row starts
            let t = r * (r + 1) / 2;
            // Reverse the mapping
            n = 2 * r - (x - t);
        }
        pass.push(seed[n]);
    }
    String::from_utf8(pass).unwrap()
}

fn part1(input: Password<'static>) -> String {
    solve(input, 0)
}

fn part2(input: Password<'static>) -> String {
    solve(input, 100_000_000_000_000)
}

fn main() {
    let solution = advent::new(default_input).part(part1).part(part2).build();
    solution.cli()
}

#[test]
fn default() {
    let input = default_input();
    assert_eq!(part1(input.clone()), "sjgdckfjgdpsdcsj");
    assert_eq!(part2(input), "psgcdpskfjjscdps");
}

#[test]
fn example() {
    let input = parse_input("Seed: abcde\nPassword start: 60\nPassword length: 8");
    assert_eq!(part1(input.clone()), "dceacbed");
    assert_eq!(part2(input), "edebcaac");
}
