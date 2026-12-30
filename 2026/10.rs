use std::collections::hash_map::Entry;

use advent::prelude::*;

fn parse_input(input: &str) -> Vec<HashMap<Vector2, Tile>> {
    input
        .split("\n\n")
        .map(|region| {
            let region: HashMap<_, _> = parse_map(region, |c| match c {
                '#' => None, // filter out, so we can just use .contains_key
                '.' => Some(Tile::Path),
                '@' => Some(Tile::Robot),
                'S' => Some(Tile::Shelter),
                _ => panic!("unexpected region `{c}`"),
            });
            region
                .into_iter()
                .filter_map(|(p, t)| t.map(|t| (p, t)))
                .collect()
        })
        .collect()
}

fn default_input() -> Vec<HashMap<Vector2, Tile>> {
    parse_input(include_input!(2026 / 10))
}

const DIRECTIONS: [Vector2; 4] = vectors!([0, -1], [0, 1], [-1, 0], [1, 0]);

#[derive(Clone, Copy)]
enum Tile {
    Path,
    Robot,
    Shelter,
}

fn robots(region: &HashMap<Vector2, Tile>) -> Vec<Vector2> {
    region
        .iter()
        .filter_map(|(&p, t)| matches!(t, Tile::Robot).some(p))
        .collect()
}

/// Constructs a distance map by doing a BFS from each shelter to every
/// possible point. This allows constant time lookups for distance from a
/// point to a shelter.
fn distances(region: HashMap<Vector2, Tile>) -> HashMap<Vector2, i64> {
    let mut q: VecDeque<_> = region
        .iter()
        .filter_map(|(&p, t)| matches!(t, Tile::Shelter).some((p, 0)))
        .collect();
    let mut distances = HashMap::new();
    while let Some((p, steps)) = q.pop_front() {
        match distances.entry(p) {
            Entry::Occupied(_) => continue,
            Entry::Vacant(e) => e.insert(steps),
        };
        q.extend(DIRECTIONS.into_iter().filter_map(|d| {
            let n = p + d;
            region.contains_key(&n).some((n, steps + 1))
        }));
    }
    distances
}

fn part1(regions: Vec<HashMap<Vector2, Tile>>) -> i64 {
    regions
        .into_iter()
        .map(|region| {
            let robots = robots(&region);
            let distances = distances(region);
            robots.iter().map(|p| distances[p]).sum::<i64>()
        })
        .product()
}

fn part2(regions: Vec<HashMap<Vector2, Tile>>) -> i64 {
    regions
        .into_iter()
        .map(|region| {
            let robots = robots(&region);
            let distances = distances(region);

            let heuristic = |robots: &Vec<Vector2>, steps: i64| {
                Reverse(steps + robots.iter().map(|p| distances[p]).max().unwrap())
            };

            let mut pq = BinaryHeap::from([(heuristic(&robots, 0), robots, 0)]);
            let mut visited = HashSet::new();
            while let Some((_, robots, steps)) = pq.pop() {
                if !visited.insert(robots.clone()) {
                    continue;
                }
                if robots.iter().all(|p| distances[p] == 0) {
                    return steps;
                }
                for d in DIRECTIONS {
                    let next = robots
                        .iter()
                        .map(|&p| {
                            let n = p + d;
                            if distances.contains_key(&n) { n } else { p }
                        })
                        .collect();
                    pq.push((heuristic(&next, steps + 1), next, steps + 1));
                }
            }
            panic!("no sequence found")
        })
        .product()
}

fn main() {
    let solution = advent::new(default_input).part(part1).part(part2).build();
    solution.cli()
}

#[test]
fn default() {
    let input = default_input();
    assert_eq!(part1(input.clone()), 34741923840);
    assert_eq!(part2(input), 801472512);
}

#[test]
fn example() {
    let input = parse_input(
        "\
###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################",
    );
    assert_eq!(part1(input.clone()), 48384);
    assert_eq!(part2(input), 11424);
}
