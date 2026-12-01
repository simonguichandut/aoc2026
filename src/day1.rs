use std::collections::HashMap;

fn parse(input: &str) -> Vec<u64> {
    input
        .split_whitespace()
        .filter_map(|s| s.parse().ok())
        .collect()
}

fn solve(nums: Vec<u64>) -> (u64, u64) {
    let mut map: HashMap<u64, u64> = HashMap::new();
    for num in nums {
        *map.entry(num).or_insert(0) += 1
    }
    let mut sorted: Vec<_> = map.iter().collect();
    sorted.sort_by(|a, b| b.1.cmp(a.1));
    (
        sorted.iter().take(3).map(|&(key, _)| key).product(),
        sorted.iter().rev().take(3).map(|&(key, _)| key).product(),
    )
}

pub fn print_solution() {
    let file = std::fs::read_to_string("inputs/1.in").unwrap();
    let nums = parse(&file);
    let (pt1, pt2) = solve(nums);
    println!("Part 1: {pt1}");
    println!("Part 2: {pt2}");
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_INPUT: &str = "57
    57
    55
    57
    76
    78
    57
    45
    43
    78
    43
    76
    43
    78
    57
    45
    57
    76
    43
    43
    76";

    #[test]
    fn test_parse() {
        println!("{:?}", parse(&TEST_INPUT));
    }

    #[test]
    fn test_pt1() {
        assert_eq!(solve(parse(&TEST_INPUT)).0, 186276);
    }

    #[test]
    fn test_pt2() {
        assert_eq!(solve(parse(&TEST_INPUT)).1, 193050);
    }
}
