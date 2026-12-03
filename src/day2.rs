use std::collections::HashMap;

const BASE_ORDER: &str = "roygbv";

fn distance_map() -> HashMap<(char, char), usize> {
    let mut map: HashMap<(char, char), usize> = HashMap::new();
    for (i, a) in BASE_ORDER.chars().enumerate() {
        for (j, b) in BASE_ORDER.chars().enumerate() {
            let distance = if i == j { 6 } else { (6 + j - i) % 6 };
            map.insert((a, b), distance);
        }
    }
    map
}

fn total_distance(input: &str) -> usize {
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
    total_distance(input)
}

fn solve_pt2(input: &str) -> usize {
    let sort_order = "rvbgyo";
    // let sort_order: String = BASE_ORDER.chars().take(1).chain(BASE_ORDER.chars().skip(1).collect::<Vec<_>>().into_iter().rev()).collect(); // does work..!
    let rank: HashMap<char, usize> = sort_order
        .chars()
        .enumerate()
        .map(|(i, c)| (c, i))
        .collect();
    let mut chars = input.chars().collect::<Vec<char>>();
    chars.sort_by_key(|c| rank.get(c).unwrap_or(&usize::MAX));
    let reordered: String = chars.into_iter().collect();
    total_distance(&reordered)
}

pub fn print_solution() {
    let file = std::fs::read_to_string("inputs/2.in").unwrap();
    let pt1 = solve_pt1(&file);
    let pt2 = solve_pt2(&file);
    println!("Part 1: {pt1}");
    println!("Part 2: {pt2}");
    // println!("Part 2: {:?}", 6 * file.len() - 5);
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
