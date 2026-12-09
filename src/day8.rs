fn solve_pt1(input: &str) -> String {
    let inputs: Vec<&str> = input
        .split("\n")
        .map(|line| line.trim().split(": ").nth(1).unwrap())
        .collect();
    let (seed, start, length): (String, usize, usize) = (
        inputs[0].to_string(),
        inputs[1].parse().unwrap(),
        inputs[2].parse().unwrap(),
    );
    let mut s = seed;
    let mut count = 0;
    while s.len() < start + length {
        let cloned = s.clone();
        let add = cloned.get(count..(count + count + 1)).unwrap();
        let reversed: String = add.chars().rev().collect();
        s.push_str(&reversed);
        count += 1
    }
    s.get(start - 1..(start - 1 + length)).unwrap().to_string()
}

fn solve_pt2(input: &str) -> &str {
    ""
}

pub fn print_solution() {
    let file = std::fs::read_to_string("inputs/8.in").unwrap();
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
        const TEST_INPUT: &str = "Seed: abcde
        Password start: 60
        Password length: 8";
        assert_eq!(solve_pt1(TEST_INPUT), "dceacbed");
    }

    #[test]
    fn test_pt2() {
        assert_eq!(0, 0);
    }
}
