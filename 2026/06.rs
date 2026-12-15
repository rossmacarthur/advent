use advent::prelude::*;

fn parse_input(input: &str) -> HashMap<i64, HashSet<i64>> {
    input
        .lines()
        .flat_map(|line| {
            let int = |s: &str| s.parse().unwrap();
            let (src, dsts) = line.split_once('-').unwrap();
            let src = int(src);
            dsts.split(",").map(int).map(move |dst| vector![src, dst])
        })
        .fold(HashMap::new(), |mut acc, w| {
            acc.entry(w.x).or_insert_with(HashSet::new).insert(w.y);
            acc.entry(w.y).or_insert_with(HashSet::new).insert(w.x);
            acc
        })
}

fn default_input() -> Input {
    let graph = parse_input(include_input!(2026 / 06));
    Input {
        graph,
        lights: vectors![[47, 30], [29, 59]],
        dst: 2026,
    }
}

#[derive(Clone)]
struct Input {
    graph: HashMap<i64, HashSet<i64>>,
    lights: [Vector2; 2],
    dst: i64,
}

fn distances(graph: &HashMap<i64, HashSet<i64>>, start: i64) -> HashMap<i64, i64> {
    let mut distances = HashMap::from_iter([(start, 0)]);
    let mut q = VecDeque::from([start]);
    while let Some(light) = q.pop_front() {
        for &next in &graph[&light] {
            if distances.contains_key(&next) {
                continue;
            }
            distances.insert(next, distances[&light] + 1);
            q.push_back(next);
        }
    }
    distances
}

fn corner_dists(graph: &HashMap<i64, HashSet<i64>>) -> [HashMap<i64, i64>; 4] {
    let corners: [_; 4] = graph
        .iter()
        .filter_map(|(&light, neighbors)| (neighbors.len() == 2).some(light))
        .collect_array();
    corners.map(|corner| distances(graph, corner))
}

fn part1(input: Input) -> i64 {
    let Input { graph, .. } = input;
    let dists = corner_dists(&graph);
    graph
        .keys()
        .copied()
        .find(|&l| dists.iter().map(|d| d[&l]).collect::<HashSet<_>>().len() == 1)
        .unwrap()
}

fn part2(input: Input) -> String {
    let Input { graph, lights, dst } = input;
    let dists = corner_dists(&graph);

    let find_delta = move |expected| {
        dists
            .iter()
            .find_map(|d| {
                let ref_ = d[&2] - d[&1];
                let dst = d[&dst] - d[&1];
                (ref_ == expected).some(dst)
            })
            .unwrap()
    };

    let delta = lights[1] - lights[0];
    let dst_sum = find_delta(delta.x + delta.y);
    let dst_diff = find_delta(delta.x - delta.y);
    let dx = (dst_sum + dst_diff) / 2;
    let dy = (dst_sum - dst_diff) / 2;
    let dst = lights[0] + vector![dx, dy];
    format!("{},{}", dst.x, dst.y)
}

fn main() {
    let solution = advent::new(default_input).part(part1).part(part2).build();
    solution.cli()
}

#[test]
fn default() {
    let input = default_input();
    assert_eq!(part1(input.clone()), 1072);
    assert_eq!(part2(input), "31,38");
}

#[test]
fn example() {
    let graph = parse_input(
        "\
7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3",
    );
    let input = Input {
        graph,
        lights: vectors![[11, 20], [10, 22]],
        dst: 7,
    };
    assert_eq!(part1(input.clone()), 6);
    assert_eq!(part2(input), "12,22");
}
