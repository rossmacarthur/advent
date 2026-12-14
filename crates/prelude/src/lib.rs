pub use std::cmp;
pub use std::cmp::{Ordering, Reverse, max, min};
pub use std::collections::{BTreeMap, BTreeSet, BinaryHeap, VecDeque};
pub use std::iter;
pub use std::mem;

pub use ahash::{HashMap, HashMapExt as _, HashSet, HashSetExt as _};
pub use either::Either;
pub use itermore::{
    IterArrayChunks as _, IterArrayCombinations as _, IterArrayCombinationsWithReps as _,
    IterArrayWindows as _, IterCartesianProduct as _, IterCircularArrayWindows as _,
    IterCollectArray as _, IterCombinations as _, IterCombinationsWithReps as _, IterMinMax as _,
    IterNextChunk as _, IterSorted as _, cartesian_product,
};
pub use itertools_shim::ItertoolsShim;
pub use regex_macro::regex;
pub use then::Some as _;
pub use vectrix::{Matrix, Vector, vector};

pub type Vector2 = vectrix::Vector<i64, 2>;
pub type Vector3 = vectrix::Vector<i64, 3>;
pub type Vector4 = vectrix::Vector<i64, 4>;

#[macro_export]
macro_rules! include_input {
    ($year:literal / $day:literal) => {{
        include_str!(concat!(
            "../input/",
            stringify!($year),
            "/",
            stringify!($day),
            ".txt"
        ))
    }};
}

#[macro_export]
macro_rules! vectors {
    ($([$($e:expr),+]),+ $(,)?) => {
        [$($crate::vector![$($e,)+],)+]
    };
}

/// Returns the greatest common divisor of two numbers.
pub fn gcd(mut x: i64, mut y: i64) -> i64 {
    while x != 0 {
        let tmp = x;
        x = y % tmp;
        y = tmp;
    }
    y.abs()
}

/// Returns the least common multiple of two numbers.
#[track_caller]
pub fn lcm(x: i64, y: i64) -> i64 {
    x * y / gcd(x, y)
}

/// Parses a 2D map into a data structure of type `M`.
pub fn parse_map<M, F, V>(input: &str, parse: F) -> M
where
    M: FromIterator<(Vector2, V)>,
    F: Fn(char) -> V,
{
    input
        .lines()
        .enumerate()
        .flat_map(|(y, line)| {
            line.chars()
                .enumerate()
                .map(|(x, c)| (x, parse(c)))
                .map(move |(x, v)| (vector![x as i64, y as i64], v))
        })
        .collect()
}

/// Parses a 2D map that uses '.' for spaces and '#'/'@' for walls as a set of
/// the the wall points.
pub fn parse_map_set(input: &str) -> HashSet<Vector2> {
    let map: HashMap<_, _> = parse_map(input, |c| match c {
        '#' | '@' => Some(()),
        '.' => None,
        c => panic!("unexpected character `{c}`"),
    });
    map.into_iter().filter_map(|(k, v)| v.map(|_| k)).collect()
}
