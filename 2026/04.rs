use advent::prelude::*;

fn default_input() -> &'static str {
    include_input!(2026 / 04)
}

fn solve(line: &[u8]) -> usize {
    (1..=line.len())
        .find(|&p| {
            (0..p).all(|q| {
                let mut pat = line[q..].iter().step_by(p).filter(|&&b| b != b'?');
                match pat.next() {
                    Some(c) => pat.all(|b| b == c),
                    None => true,
                }
            })
        })
        .unwrap()
}

fn part1(input: &'static str) -> usize {
    input.lines().map(|line| solve(line.as_bytes())).sum()
}

fn part2(input: &'static str) -> usize {
    solve(input.replace(char::is_whitespace, "").as_bytes())
}

fn main() {
    let solution = advent::new(default_input).part(part1).part(part2).build();
    solution.cli()
}

#[test]
fn default() {
    let input = default_input();
    assert_eq!(part1(input), 8027);
    assert_eq!(part2(input), 1696);
}

#[test]
fn example1() {
    let input = "\
rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???";
    assert_eq!(part1(input), 16);
    assert_eq!(part2(input), 29);
}

#[test]
fn example2() {
    let input = "\
rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r";
    assert_eq!(part1(input), 31);
    assert_eq!(part2(input), 16);
}
