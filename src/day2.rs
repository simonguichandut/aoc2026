use std::collections::HashMap;

const BASE_ORDER: &str = "roygbv";

fn distance_map() -> HashMap<(char, char), usize> {
    let chars: Vec<char> = BASE_ORDER.chars().collect();
    let mut distance_map: HashMap<(char, char), usize> = HashMap::new();
    for char1 in chars.clone() {
        distance_map.insert((char1, char1), 6);
        for char2 in chars.clone() {
            if char1 != char2 {
                let ia = BASE_ORDER.chars().position(|c| c == char1).unwrap();
                let ib = BASE_ORDER.chars().position(|c| c == char2).unwrap();
                distance_map.insert((char1, char2), (6 + ib - ia) % 6);
            }
        }
    }
    distance_map
}

fn max_distance(input: &str) -> usize {
    let mut sum = 0;
    let mut char1 = 'r';
    for i in 0..input.len() {
        let char2 = input.chars().nth(i).unwrap();
        sum += distance_map().get(&(char1, char2)).unwrap();
        char1 = char2;
    }
    sum
}

fn solve_pt1(input: &str) -> usize {
    max_distance(&input)
}

fn solve_pt2(input: &str) -> usize {
    let mut counts: HashMap<char, usize> = HashMap::new();
    for c in input.chars() {
        *counts.entry(c).or_insert(0) += 1;
    }
    let reordered: String = vec![
        "r".repeat(*counts.get(&'r').unwrap_or(&0)),
        "v".repeat(*counts.get(&'v').unwrap_or(&0)),
        "b".repeat(*counts.get(&'b').unwrap_or(&0)),
        "g".repeat(*counts.get(&'g').unwrap_or(&0)),
        "y".repeat(*counts.get(&'y').unwrap_or(&0)),
        "o".repeat(*counts.get(&'o').unwrap_or(&0)),
    ]
    .join("");
    max_distance(&reordered)
}

pub fn print_solution() {
    let file = std::fs::read_to_string("inputs/2.in").unwrap();
    let pt1 = solve_pt1(&file);
    let pt2 = solve_pt2(&file);
    println!("Part 1: {pt1}");
    println!("Part 2: {pt2}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_pt1() {
        assert_eq!(solve_pt1(&"obbvb"), 16);
        assert_eq!(solve_pt1(&"roygbv"), 11);
        assert_eq!(solve_pt1(&"vbgyor"), 30);
        assert_eq!(solve_pt1(&"vvvvvv"), 35);
    }

    #[test]
    fn test_pt2() {
        assert_eq!(solve_pt2(&"rybryb"), 32);
        assert_eq!(solve_pt2(&"vrvbvg"), 33);
        assert_eq!(solve_pt2(&"groovyyoyo"), 55);
        assert_eq!(solve_pt2(&"roygbvroygbvroygbv"), 103);
    }
}
