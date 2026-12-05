fn check_valid_substring_length(barcode: &str, substring_length: usize) -> bool {
    let mut pattern: Vec<Option<char>> = vec![None; substring_length];
    for (i, c) in barcode.chars().enumerate().filter(|(_, c)| *c != '?') {
        if let Some(x) = pattern[i % substring_length]
            && x != c
        {
            return false;
        }
        pattern[i % substring_length] = Some(c);
    }
    true
}

fn solve_pt1(input: &str) -> usize {
    let mut sum = 0;
    for barcode in input.split("\n") {
        for i in 1..=barcode.len() {
            if check_valid_substring_length(barcode, i) {
                sum += i;
                break;
            }
        }
    }
    sum
}

fn solve_pt2(input: &str) -> usize {
    solve_pt1(&input.replace("\n", ""))
}

pub fn print_solution() {
    let file = std::fs::read_to_string("inputs/4.in").unwrap();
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
        let test_input: &str = "rgbrgbrgbr\n?rv\no??v???y\n??bg?v??\n??b?????\n???";
        assert_eq!(solve_pt1(&test_input), 16);
    }

    #[test]
    fn test_pt2() {
        let test_input: &str = "rro??\n?g\n?g???\n??r?????\n??g?\n??\nyy?v?o\n???v\nb?g??\n?y??v?or\n????r?o\n??\n?????\n?r??v?r";
        assert_eq!(solve_pt2(&test_input), 16);
    }
}
