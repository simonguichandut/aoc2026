fn parse(input: &str) -> (String, usize, usize) {
    let inputs: Vec<&str> = input
        .split("\n")
        .map(|line| line.trim().split(": ").nth(1).unwrap())
        .collect();
    (
        inputs[0].to_string(),
        inputs[1].parse().unwrap(),
        inputs[2].parse().unwrap(),
    )
}

fn sn(n: usize, seed: &str) -> char {
    if n <= seed.len() {
        return seed.chars().nth(n - 1).unwrap(); // convert to 0-based indexing only here
    }
    // Need to find the step x>=1 in which letter n>=1 was placed
    // The length of the string after x iterations is N = L + 1 + 2 + 3 + ... + x = L + x(x+1)/2, where L is the length of the seed
    // We can solve N>=n this to find x = ceil[0.5*(-1+sqrt{1+8(n-L)})]
    // The index of the first letter of the current section is b = L + x(x+1)/2 - (x-1). Our distance from that is n-b.
    // We can work out with pen & paper that s(n) = s(2x-1-n+b)
    let x0: f64 = 0.5 * (-1.0 + f64::sqrt(1.0 + (8 * (n - seed.len())) as f64));
    let xceil = f64::ceil(x0);
    let x = xceil as usize;
    let b: usize = seed.len() + x * (x + 1) / 2 - (x - 1);
    sn(2 * x - 1 - (n - b), seed) // parenthesis avoid saturating sub error
}

fn get_password(seed: &str, start: usize, length: usize) -> String {
    (start..(start + length)).map(|n| sn(n, seed)).collect()
}

pub fn print_solution() {
    let file = std::fs::read_to_string("inputs/8.in").unwrap();
    let (seed, start, length) = parse(&file);
    println!("Part 1: {:?}", get_password(&seed, start, length));
    println!(
        "Part 2: {:?}",
        get_password(&seed, start + 100000000000000, length)
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_INPUT: &str = "Seed: abcde
    Password start: 60
    Password length: 8";

    #[test]
    fn test_sn() {
        let (seed, _, _) = parse(TEST_INPUT);
        assert_eq!((1..=5).map(|n| sn(n, &seed)).collect::<String>(), seed); // base case
        assert_eq!(sn(6, &seed), 'a');
        assert_eq!(sn(11, &seed), 'c');
    }

    #[test]
    fn test_pt1() {
        let (seed, start, length) = parse(TEST_INPUT);
        assert_eq!(get_password(&seed, start, length), "dceacbed");
    }
}
