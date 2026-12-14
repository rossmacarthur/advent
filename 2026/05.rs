use advent::prelude::*;

fn parse_input(input: &str) -> Vec<Button> {
    input
        .split_whitespace()
        .map(|btn| {
            let btn = btn.strip_prefix('[').unwrap();
            let btn = btn.strip_suffix(']').unwrap();
            let int = |s: &str| s.parse().unwrap();
            if btn == "bksp" {
                Button::Bksp
            } else if btn == "oct" {
                Button::Oct
            } else if btn.contains("->") {
                let [from, to] = btn.split("->").map(int).next_array().unwrap();
                Button::Replace(from, to)
            } else if let Some(d) = btn.strip_prefix("*") {
                Button::Mul(int(d))
            } else if let Some(d) = btn.strip_prefix("/") {
                Button::Div(int(d))
            } else {
                Button::Append(int(btn))
            }
        })
        .collect()
}

fn default_input() -> Vec<Button> {
    parse_input(include_input!(2026 / 05))
}

#[derive(Debug, Clone, Copy)]
enum Button {
    Bksp,
    Append(usize),
    Mul(usize),
    Div(usize),
    Replace(usize, usize),
    Oct,
}

fn push(btn: Button, n: usize) -> usize {
    match btn {
        Button::Bksp => n / 10,
        Button::Append(d) => n * 10 + d,
        Button::Mul(d) => n * d,
        Button::Div(d) => n / d,
        Button::Replace(a, b) => {
            let mut result = 0;
            let mut place = 1;
            let mut state = n;
            loop {
                let d = state % 10;
                let d = if d == a { b } else { d };
                result += d * place;
                state /= 10;
                if state == 0 {
                    break;
                }
                place *= 10;
            }
            result
        }
        Button::Oct => {
            let mut result = 0;
            let mut place = 1;
            let mut state = n;
            while state > 0 {
                result += (state % 8) * place;
                state /= 8;
                place *= 10;
            }
            result
        }
    }
}

fn part1(buttons: Vec<Button>) -> usize {
    let mut all = HashSet::new();
    for btns in buttons.into_iter().array_combinations_with_reps::<3>() {
        let mut n = 0;
        for btn in btns {
            n = push(btn, n);
            all.insert(n);
        }
    }
    all.into_iter().sum()
}

fn part2(buttons: Vec<Button>) -> usize {
    let mut visited = HashSet::new();
    let mut q = VecDeque::from([0]);
    while let Some(n) = q.pop_front() {
        if !visited.insert(n) {
            continue;
        }
        q.extend(
            buttons
                .iter()
                .map(|&btn| push(btn, n))
                .filter(|&n| n < 10_000),
        );
    }
    visited.into_iter().sum()
}

fn main() {
    let solution = advent::new(default_input).part(part1).part(part2).build();
    solution.cli()
}

#[test]
fn default() {
    let input = default_input();
    assert_eq!(part1(input.clone()), 14771);
    assert_eq!(part2(input), 43203833);
}

#[test]
fn example() {
    let input = parse_input("[9] [*9] [/2] [1->9] [oct] [bksp]");
    assert_eq!(part1(input.clone()), 4268);
    assert_eq!(part2(input), 35332647);
}
