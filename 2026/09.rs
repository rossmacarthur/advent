use std::ops::Deref;

use advent::prelude::*;

fn parse_input(input: &str) -> HashMap<Vector2, Trace> {
    parse_map(input, |c| match c {
        '#' => Trace::new([]),
        '.' => Trace::new([N, S, E, W]),
        '|' => Trace::new([N, S]),
        '-' => Trace::new([E, W]),
        'F' => Trace::new([S, E]),
        '7' => Trace::new([S, W]),
        'L' => Trace::new([N, E]),
        'J' => Trace::new([N, W]),
        _ => panic!("unexpected character `{c}`"),
    })
}

fn default_input() -> HashMap<Vector2, Trace> {
    parse_input(include_input!(2026 / 09))
}

const N: Vector2 = vector![0, -1];
const S: Vector2 = vector![0, 1];
const E: Vector2 = vector![1, 0];
const W: Vector2 = vector![-1, 0];

// Tiny stack-allocated variable length array (0 <= len < 4)
#[derive(Clone, Copy, Default, PartialEq, Eq)]
struct Trace {
    dirs: [Vector2; 4],
    len: usize,
}

impl Deref for Trace {
    type Target = [Vector2];

    fn deref(&self) -> &Self::Target {
        &self.dirs[..self.len]
    }
}

impl Trace {
    fn new<I: IntoIterator<Item = Vector2>>(iter: I) -> Self {
        let mut w = Self::default();
        for d in iter {
            w.dirs[w.len] = d;
            w.len += 1;
        }
        w
    }

    fn filter(&self, keep: impl FnMut(&Vector2) -> bool) -> Self {
        Self::new(self.iter().copied().filter(keep))
    }
}

fn solve(mut board: HashMap<Vector2, Trace>, part2: bool) -> i64 {
    let total = board.values().filter(|w| !w.is_empty()).count();
    let mut prev = HashMap::new();
    while prev != board {
        prev = board.clone();

        for (&p, t) in &prev {
            if t.len() == 2 {
                continue;
            }

            // All possible ways of connecting this wire
            let mut candidates = t.filter(|d| board.get(&(p + d)).is_some_and(|w| w.contains(&-d)));

            // Ways that connect to a resolved wire, we are forced to resolve
            // the current wire to these if there are only two.
            let forced = candidates.filter(|&d| board[&(p + d)].len() == 2);

            match *forced {
                [_, _] => {
                    candidates = forced;
                }
                [mut d] if part2 => {
                    // There is one forced way of connecting this wire. We
                    // follow the connections and ensure that no smaller loop
                    // is created. E.g. consider the following resolved wires
                    // and candidates p and q.
                    //
                    //  ....
                    //  .p7.
                    //  .qJ.
                    //  ....
                    //
                    // If we are at p, we follow the one forced candidate to 7,
                    // then to J until we reach the unresolved wire q. Allowing
                    // q to connect to p would make a closed loop which we know
                    // cannot be the case.
                    //
                    // To prevent this, we remove the direction from p to q
                    // from the candidates of p.
                    let mut q = p + d;
                    let mut count = 2; // p and first q
                    while let [a, b] = *board[&q] {
                        d = if a == -d { b } else { a };
                        q += d;
                        count += 1;
                    }
                    // This is just to check that we didn't just traverse the
                    // entire board
                    if count < total {
                        candidates = candidates.filter(|&d| d != q - p);
                    }
                }
                _ => {}
            }

            board.insert(p, candidates);
        }
    }
    board
        .into_iter()
        .map(|(p, t)| {
            let t = match *t {
                [] => 0,
                [N, S] => 2,
                [E, W] => 3,
                [S, E] => 5,
                [S, W] => 7,
                [N, E] => 11,
                [N, W] => 13,
                _ if part2 => unreachable!("failed to resolve all traces"),
                _ => 0,
            };
            t * (1 + p.y + p.x * 1000)
        })
        .sum()
}

fn part1(board: HashMap<Vector2, Trace>) -> i64 {
    solve(board, false)
}

fn part2(board: HashMap<Vector2, Trace>) -> i64 {
    solve(board, true)
}

fn main() {
    let solution = advent::new(default_input).part(part1).part(part2).build();
    solution.cli()
}

#[test]
fn default() {
    let input = default_input();
    assert_eq!(part1(input.clone()), 8028864417);
    assert_eq!(part2(input), 8755174052);
}

#[test]
fn example1() {
    let input = parse_input(
        "\
...#..
......
F...F.
L..7..
......
...#..",
    );

    assert_eq!(part1(input.clone()), 290521);
    assert_eq!(part2(input), 662985);
}

#[test]
fn example2() {
    let input = parse_input(
        "\
..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........",
    );
    assert_eq!(part1(input.clone()), 1853455);
    assert_eq!(part2(input), 2663193);
}
