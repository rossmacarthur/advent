use advent::prelude::*;

fn parse_input(input: &str) -> Vec<i64> {
    input
        .trim()
        .bytes()
        .map(|b| match b"rvbgyo".iter().position(|&x| b == x) {
            Some(i) => i as i64,
            None => panic!("unexpected byte `{b}`"),
        })
        .collect()
}

fn default_input() -> Vec<i64> {
    parse_input(include_input!(2026 / 02))
}

fn solve(prog: Vec<i64>) -> i64 {
    let prog = prog.into_iter();
    prog.clone()
        .zip(iter::chain([0], prog))
        .map(|(a, b)| 6 - (a - b).rem_euclid(6))
        .sum()
}

fn part1(prog: Vec<i64>) -> i64 {
    solve(prog)
}

fn part2(mut prog: Vec<i64>) -> i64 {
    prog.sort_unstable();
    solve(prog)
}

fn main() {
    let solution = advent::new(default_input).part(part1).part(part2).build();
    solution.cli()
}

#[test]
fn default() {
    let input = default_input();
    assert_eq!(part1(input.clone()), 3716);
    assert_eq!(part2(input), 6217);
}

#[test]
fn example() {
    let input = parse_input("obbvb\n");
    assert_eq!(part1(input), 16);

    let input = parse_input("rybryb\n");
    assert_eq!(part2(input), 32);
}
