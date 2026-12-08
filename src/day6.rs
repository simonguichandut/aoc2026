use std::collections::{HashMap, HashSet, VecDeque};

fn parse(input: &str) -> HashMap<usize, HashSet<usize>> {
    let mut map: HashMap<usize, HashSet<usize>> = HashMap::new();
    for line in input.split("\n") {
        let (node, other_nodes) = line.split_once("-").unwrap();
        let node: usize = node.parse().unwrap();
        for other in other_nodes.split(",") {
            let other: usize = other.parse().unwrap();
            map.entry(node as usize).or_default().insert(other);
            map.entry(other).or_default().insert(node);
        }
    }
    map
}

fn solve_pt1(input: &str) -> usize {
    let mut map = parse(input);
    while map.len() > 1 {
        let mut perimeter: HashSet<&usize> = HashSet::new();

        for node in map.keys() {
            if map.get(&node).unwrap().len() <= 3 {
                perimeter.insert(node);
            }
        }

        let perimeter: HashSet<usize> = map
            .iter()
            .filter(|(_, neighbors)| neighbors.len() <= 3)
            .map(|(&node, _)| node)
            .collect();

        for neighbors in map.values_mut() {
            neighbors.retain(|x| !perimeter.contains(x));
        }

        for node in perimeter {
            map.remove(&node);
        }
    }
    *map.keys().next().unwrap()
}

fn manhattan_distances(map: HashMap<usize, HashSet<usize>>, start: usize) -> [isize; 3] {
    let mut distances = [None; 3];
    let mut queue = VecDeque::from([(start, 0)]);
    let mut visited = HashSet::from([start]);
    while let Some((node, dist)) = queue.pop_front() {
        match node {
            1 => distances[0] = Some(dist),
            2 => distances[1] = Some(dist),
            3 => distances[2] = Some(dist),
            _ => (),
        }

        if distances.iter().all(Option::is_some) {
            break;
        }

        if let Some(neighbors) = map.get(&node) {
            for &next in neighbors {
                if visited.insert(next) {
                    queue.push_back((next, dist + 1));
                }
            }
        }
    }
    distances.map(Option::unwrap)
}

fn solve_pt2(input: &str, coords: [(isize, isize); 3], target: usize) -> String {
    // Let node 1 be at (x_1,y_1), 2 at (x_2,y_2), 3 at (x_3,y_3) (contained in `coords`).
    // We are looking for (x_n,y_n) where n is `target`.
    // Regardless of orientation, the following must be true:
    // |x_i-x_n| + |y_i-y_n| = d_in
    // where i={1,2,3} and d_in is the *manhattan distance* from i to n (which we can find via BFS)
    // There are four possible versions of each equation. Considering only the first two and rearranging terms:
    // ± x_n ±~ y_n = d_1n ± x_1 ±~ y_1
    // ±' x_n ±^ y_n = d_1n ±' x_2 ±^ y_2,
    // where we distinguish ±, ±~, ±', ±^ as independent +/- symbols. In matrix form:
    // | ±1  ±~1 | | x_n | = | d_1n ± x_1 ±~ y_1 |
    // | ±'1  ±^1 | | y_n |   | d_2n ±' x_2 ±^ y_2 |
    // Of the 16 versions of this equation, 8 have non-zero determinant. The possible solutions are:
    // [x1, y1] = 1/2 [±?A + ±?B, ±?A + ±?B],
    // where ±? indicates exactly one of those terms is positive or exactly one is negative (8 options),
    // and A=d_1n ±? x_1 ±? y_1, B=d_2n ±? x_2 ±? y_2, again with the same rule.
    // The correct solution is the only one that obeys the i=3 equation.
    let map = parse(input);
    let [(x1, y1), (x2, y2), (x3, y3)] = coords;
    let [d1, d2, d3] = manhattan_distances(map, target);
    // println!("{d1} {d2} {d3}");
    let mut possibilities = vec![
        (
            -(d1 - x1 + y1) + (d2 + x2 + y2),
            (d1 - x1 + y1) + (d2 + x2 + y2),
        ),
        (
            (d1 + x1 + y1) - (d2 - x2 + y2),
            (d1 + x1 + y1) + (d2 - x2 + y2),
        ),
        (
            (d1 + x1 - y1) + (d2 + x2 + y2),
            -(d1 + x1 - y1) + (d2 + x2 + y2),
        ),
        (
            (d1 + x1 + y1) + (d2 + x2 - y2),
            (d1 + x1 + y1) - (d2 + x2 - y2),
        ),
    ];
    possibilities.extend(possibilities.clone().iter().map(|(x, y)| (-x, -y)));
    possibilities
        .iter_mut()
        .for_each(|point| *point = (point.0 / 2, point.1 / 2));
    // println!("{d1} {d2} {d3}");
    // println!("{:?}", possibilities);
    for (xn, yn) in possibilities {
        if (xn - x1).abs() + (yn - y1).abs() == d1
            && (xn - x2).abs() + (yn - y2).abs() == d2
            && (xn - x3).abs() + (yn - y3).abs() == d3
        {
            return format!("{xn},{yn}");
        }
    }
    "None found".to_string()
}

pub fn print_solution() {
    let file = std::fs::read_to_string("inputs/6.in").unwrap();
    let pt1 = solve_pt1(&file);
    let pt2 = solve_pt2(&file, [(47, 30), (29, 59), (56, 35)], 2026);
    println!("Part 1: {pt1}");
    println!("Part 2: {pt2}");
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_INPUT: &str = "7-8\n6-9,8\n1-4,6\n5-7,6,2\n9-2,4\n3-1\n8-3";

    #[test]
    fn test_pt1() {
        assert_eq!(solve_pt1(&TEST_INPUT), 6);
    }

    #[test]
    fn test_pt2() {
        assert_eq!(
            solve_pt2(&TEST_INPUT, [(11, 20), (10, 22), (12, 20)], 7),
            "12,22"
        );
    }
}
