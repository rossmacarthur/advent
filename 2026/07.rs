use advent::prelude::*;

fn parse_input(input: &'static str) -> Vec<(Location, Instruction)> {
    input
        .lines()
        .map(|line| {
            let (loc, instr) = line.split_once(" is ").unwrap();

            let parse = |s: &str| -> [i64; 2] {
                s.split(",")
                    .map(str::parse)
                    .map(Result::unwrap)
                    .collect_array()
            };

            let instr = if let Some(at) = instr.strip_prefix("at ") {
                let [x, y] = parse(at);
                Instruction::At { x, y }
            } else if let Some((d, o)) = instr.split_once(" from ") {
                let [dx, dy] = parse(d);
                Instruction::From { o, dx, dy }
            } else if let Some(between) = instr.strip_prefix("between ") {
                let (a, b) = between.split_once(" and ").unwrap();
                Instruction::Between { a, b }
            } else {
                panic!("unexpected instruction `{instr}`")
            };
            (loc, instr)
        })
        .collect()
}

fn default_input() -> Vec<(Location, Instruction)> {
    parse_input(include_input!(2026 / 07))
}

type Location = &'static str;

#[derive(Debug, Clone, Copy)]
enum Instruction {
    At { x: i64, y: i64 },
    From { o: Location, dx: i64, dy: i64 },
    Between { a: Location, b: Location },
}

fn part1(instrs: Vec<(Location, Instruction)>) -> String {
    fn find(instrs: &[(Location, Instruction)], loc: Location) -> Vector2 {
        let &(_, instr) = instrs.iter().find(|&(l, _)| *l == loc).unwrap();
        match instr {
            Instruction::At { x, y } => vector![x, y],
            Instruction::From { o, dx, dy } => find(instrs, o) + vector![dx, dy],
            Instruction::Between { a, b } => {
                let a = find(instrs, a);
                let b = find(instrs, b);
                (a + b) / 2
            }
        }
    }
    let p = find(&instrs, "SHOVEL");
    format!("{},{}", p.x, p.y)
}

fn part2(instrs: Vec<(Location, Instruction)>) -> String {
    // First we can represent each instruction as a linear equation:
    //
    // Instr::At      =>            1C =   (x, y)
    // Instr::From    =>       1B - 1C = (dx, dy)
    // Instr::Between =>  2A - 1B - 1C =   (0, 0)
    //
    // Now these instructions are a system of linear equations which we can
    // represent as:
    //
    //   MQ = R
    //
    // Where M is a coefficient matrix with each column representing a location
    //       Q is a matrix containing the unknown coordinates of each location
    //       R is a matrix containing the known coordinates or coordinate differences
    //
    // ┌             ┐ ┌        ┐   ┌         ┐
    // │  0   0   1  │ │ Ax  Ay │   │  x   y  │
    // │  0   1  -1  │ │ Bx  By │ = │ dx  dy  │
    // │  2  -1  -1  │ │ Cx  Cy │   │  0   0  │
    // └             ┘ └        ┘   └         ┘
    //
    // Then we use fraction-free Guassian elimination to eliminate coefficients
    // until we solve for our target location ('X').

    // Decide on a matrix column for each location, including those that may
    // only be referred to in other instructions.
    let cols = {
        let mut cols = HashMap::new();
        for &(loc, instr) in &instrs {
            let mut insert = |l| {
                let c = cols.len();
                cols.entry(l).or_insert(c);
            };
            match instr {
                Instruction::At { .. } => {
                    insert(loc);
                }
                Instruction::From { o, .. } => {
                    insert(loc);
                    insert(o);
                }
                Instruction::Between { a, b } => {
                    insert(loc);
                    insert(a);
                    insert(b);
                }
            }
        }
        cols
    };
    let target = cols["X"];

    // Build an m x n augmented matrix containing the coefficients and values
    let n = cols.len() + 2; // total columns
    let cx = cols.len(); // column for the x value
    let cy = cx + 1; // column for the y value

    let mut matrix: Vec<_> = instrs
        .into_iter()
        .map(|(loc, instr)| {
            let mut row = vec![0i64; n];
            match instr {
                Instruction::At { x, y } => {
                    row[cols[loc]] = 1;
                    row[cx] = x;
                    row[cy] = y;
                }
                Instruction::From { o, dx, dy } => {
                    row[cols[loc]] += 1;
                    row[cols[o]] -= 1;
                    row[cx] = dx;
                    row[cy] = dy;
                }
                Instruction::Between { a, b } => {
                    row[cols[loc]] += 2;
                    row[cols[a]] -= 1;
                    row[cols[b]] -= 1;
                    // (value is zero)
                }
            }
            row
        })
        .collect();

    // We want to order the target last so that the matrix is reduced as much
    // as possible by the time we get to it
    let cols = (0..cols.len()).filter(|&c| c != target).chain([target]);

    // Guassian elimination
    let mut pivot = 0;
    let mut result_row = None;
    for c in cols {
        // First, find the next appropriate row to use as the next pivot: the
        // first row with a non-zero coefficient in the current working column.
        let Some(r) = matrix[pivot..].iter().position(|row| row[c] != 0) else {
            continue;
        };
        if c == target {
            result_row = Some(pivot);
        }
        // Put the pivot row into position
        matrix.swap(pivot, pivot + r);

        // Next, we split the matrix into the upper/lower parts, so that they
        // can be borrowed independently.
        let (upper, lower) = matrix.split_at_mut(pivot + 1);
        let p = &upper[pivot][c];

        // Now, eliminate the current column for all lower rows by effectively
        // substituting the pivot row into each lower row.
        //
        // Where
        //   p  is the coefficient value in the pivot row
        //   f  is the coefficient value to be eliminated
        //   fv is the column value in the row
        //   pv is the column value in the pivot
        //
        // For each row the resultant value at each point is
        //
        //   v = p * fv - f * pv
        //
        // Because at the pivot column:
        //
        //   p * f - f * p = 0
        //
        // This eliminates the unknown
        //
        for row in lower {
            let fv = row[c];
            if fv == 0 {
                continue;
            }
            for (v, &pv) in row.iter_mut().zip(&upper[pivot]) {
                *v = p * *v - fv * pv;
            }

            // Because we are not using fractions, the coefficients and values
            // can grow very quickly. We reduce each row by it's greatest common
            // divisor to prevent this.
            if let div = row.iter().copied().fold(0, gcd)
                && div > 1
            {
                for v in row.iter_mut() {
                    *v /= div;
                }
            }
        }

        pivot += 1;
    }

    let r = result_row.expect("target location is not uniquely determined");

    // Because we did fraction-free Gaussian elimination, the coefficient here
    // is not necessarily 1 so we must divide the result by the coefficient to
    // get the final x and y.
    let p = matrix[r][target];
    let x = matrix[r][cx] / p;
    let y = matrix[r][cy] / p;
    format!("{x},{y}")
}

fn main() {
    let solution = advent::new(default_input).part(part1).part(part2).build();
    solution.cli()
}

#[test]
fn default() {
    let input = default_input();
    assert_eq!(part1(input.clone()), "11063,10112");
    assert_eq!(part2(input), "19168,18757");
}

#[test]
fn example() {
    let input = parse_input(
        "\
A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B",
    );
    assert_eq!(part1(input), "10185,13797");
}
