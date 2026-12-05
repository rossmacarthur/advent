use advent::prelude::*;

fn parse_input(input: &str) -> HashSet<Vector2> {
    parse_map_set(input)
}

fn default_input() -> HashSet<Vector2> {
    parse_input(include_input!(2026 / 03))
}

fn solve<F>(trees: &HashSet<Vector2>, pred: F) -> usize
where
    F: Fn(Vector2) -> bool,
{
    cartesian_product!(trees, trees)
        .filter(|&(&p1, &p2)| {
            let d = p1 - p2;
            let r = vector![-d.y, d.x];
            d.x > 0 && pred(d) && trees.contains(&(p1 + r)) && trees.contains(&(p2 + r))
        })
        .count()
}

fn part1(trees: HashSet<Vector2>) -> usize {
    solve(&trees, |d| d.y == 0)
}

fn part2(trees: HashSet<Vector2>) -> usize {
    solve(&trees, |d| d.y >= 0)
}

fn main() {
    let solution = advent::new(default_input).part(part1).part(part2).build();
    solution.cli()
}

#[test]
fn default() {
    let input = default_input();
    assert_eq!(part1(input.clone()), 312);
    assert_eq!(part2(input), 1417);
}

#[test]
fn example1() {
    let inputs = "\
#...#
.....
.....
.....
#...#

.#..#
.....
.....
.#..#
.....

.....
.....
.##..
.##..
.....

#.###
.##.#
##.##
.#.#.
.##.#"
        .split("\n\n");
    for input in inputs {
        let input = parse_input(input);
        assert_eq!(part1(input), 1);
    }
}

#[test]
fn example2() {
    let inputs = "\
#..#
.##.
.##.
#..#

#...#
.....
..#.#
.....
#.#.#

#...#..
.......
..#...#
.......
#...#..
.......
..#...#

.##..
.##.#
.....
#.##.
..##."
        .split("\n\n");
    for input in inputs {
        assert_eq!(part1(parse_input(input)), 2);
    }
}

#[test]
fn example3() {
    let input = parse_input(
        "\
#.#.#
.....
#.#.#
.....
#.#.#",
    );
    assert_eq!(part1(input), 5);
}
#[test]
fn example4() {
    let input = parse_input(
        "\
#####
#####
#####
#####
#####",
    );
    assert_eq!(part1(input), 30);
}

#[test]
fn example5() {
    let inputs = "\
#...#
.....
.....
.....
#...#

.#...
....#
.....
#....
...#.

..#..
.....
#...#
.....
..#..

....#..
.......
#......
.......
......#
.......
..#...."
        .split("\n\n");
    for input in inputs {
        assert_eq!(part2(parse_input(input)), 1);
    }
}

#[test]
fn example6() {
    let inputs = "\
#..#..#
.......
.......
#..#..#
.......
.......
#..#..#

..#....
....#..
.#....#
...#...
#....#.
..#....
....#..
"
    .split("\n\n");
    for input in inputs {
        assert_eq!(part2(parse_input(input)), 6);
    }
}

#[test]
fn example7() {
    let input = parse_input(
        "\
#.###
.##.#
##.##
.#.#.
.##.#",
    );
    assert_eq!(part2(input), 5);
}
#[test]
fn example8() {
    let input = parse_input(
        "\
#######
#######
#######
#######
#######
#######
#######",
    );
    assert_eq!(part2(input), 196);
}
