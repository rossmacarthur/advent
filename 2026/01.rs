use advent::prelude::*;

fn parse_input(input: &str) -> Vec<i64> {
    input.lines().map(str::parse).map(Result::unwrap).collect()
}

fn default_input() -> Vec<i64> {
    parse_input(include_input!(2026 / 01))
}

fn sorted_by_freq(input: Vec<i64>) -> impl DoubleEndedIterator<Item = i64> {
    input
        .into_iter()
        .fold(HashMap::<_, usize>::new(), |mut acc, id| {
            *acc.entry(id).or_default() += 1;
            acc
        })
        .into_iter()
        .sorted_by_key(|(_, count)| *count)
        .map(|(id, _)| id)
}

fn part1(input: Vec<i64>) -> i64 {
    sorted_by_freq(input).rev().take(3).product()
}

fn part2(input: Vec<i64>) -> i64 {
    sorted_by_freq(input).take(3).product()
}

fn main() {
    let solution = advent::new(default_input).part(part1).part(part2).build();
    solution.cli()
}

#[test]
fn default() {
    let input = default_input();
    assert_eq!(part1(input.clone()), 50516100);
    assert_eq!(part2(input), 65444400);
}

#[test]
fn example() {
    let input = parse_input(
        "57\n57\n55\n57\n76\n78\n57\n45\n43\n78\n43\n76\n43\n78\n57\n45\n57\n76\n43\n43\n76",
    );
    assert_eq!(part1(input.clone()), 186276);
    assert_eq!(part2(input), 193050);
}
