use std::collections::{HashMap, HashSet};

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

        if perimeter.is_empty() {
            break;
        }

        for neighbors in map.values_mut() {
            neighbors.retain(|x| !perimeter.contains(x));
        }

        for node in perimeter {
            map.remove(&node);
        }
    }
    *map.keys().next().unwrap()
}

// Manhattan distance from origin to target given a graph..
fn manhattan_distance(map: HashMap<usize, HashSet<usize>>, origin: usize, target: usize) -> usize {
    if map.get(&origin).unwrap().contains(&target) {
        return 1;
    }
    0
}

fn solve_pt2(input: &str, coords: Vec<(usize, usize)>, target: usize) -> &str {
    let map = parse(input);
    ""
}

pub fn print_solution() {
    let file = std::fs::read_to_string("inputs/6.in").unwrap();
    let pt1 = solve_pt1(&file);
    let pt2 = solve_pt2(&file, vec![(47, 30), (29, 59), (56, 35)], 2026);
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
            solve_pt2(&TEST_INPUT, vec![(11, 20), (10, 22), (12, 20)], 7),
            "12,22"
        );
    }
}
