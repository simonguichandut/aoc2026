use std::collections::HashSet;

#[derive(Debug)]
enum Button {
    Append(String),
    Mul(usize),
    Div(usize),
    Replace(String, String),
    Oct,
    Bksp,
    Error,
}

impl From<String> for Button {
    fn from(s: String) -> Self {
        if s.len() == 1 {
            return Button::Append(s);
        }
        if s.contains("*") {
            return Button::Mul(s.chars().nth(1).unwrap().to_digit(10).unwrap() as usize);
        }
        if s.contains("/") {
            return Button::Div(s.chars().nth(1).unwrap().to_digit(10).unwrap() as usize);
        }
        if s.contains("->") {
            let a = s.chars().next().unwrap().to_string();
            let b = s.chars().next_back().unwrap().to_string();
            return Button::Replace(a, b);
        }
        if s == "oct" {
            return Button::Oct;
        }
        if s == "bksp" {
            return Button::Bksp;
        }
        Button::Error
    }
}

fn parse(input: &str) -> Vec<Button> {
    input
        .split_whitespace()
        .map(|s| s.strip_circumfix("[", "]").unwrap().to_owned().into())
        .collect()
}

impl Button {
    fn apply(&self, num: &usize) -> usize {
        let mut result = num.to_string();
        match self {
            Button::Append(a) => {
                result.push_str(a);
            }
            Button::Mul(a) => result = (num * a).to_string(),
            Button::Div(a) => result = (num / a).to_string(),
            Button::Replace(a, b) => {
                result = result.replace(a, b);
            }
            Button::Oct => result = format!("{num:o}"),
            Button::Bksp => {
                if result.len() == 1 {
                    result = "0".to_string();
                } else {
                    result = result[..result.len() - 1].to_string()
                }
            }
            Button::Error => panic!("Cannot apply Error"),
        }
        result.parse().unwrap()
    }
}

fn solve_pt1(buttons: &Vec<Button>) -> usize {
    let mut nums: HashSet<usize> = HashSet::new();
    nums.insert(0);
    for _ in 0..3 {
        let mut adds: Vec<usize> = Vec::new();
        for num in &nums {
            for button in buttons {
                let new: usize = button.apply(num);
                adds.push(new);
            }
        }
        for num in adds {
            nums.insert(num);
        }
    }
    nums.iter().sum()
}

fn solve_pt2(buttons: &Vec<Button>) -> usize {
    let mut nums: HashSet<usize> = HashSet::new();
    nums.insert(0);
    loop {
        let mut adds: Vec<usize> = Vec::new();
        for num in &nums {
            for button in buttons {
                let result: usize = button.apply(num);
                if result <= 9999 {
                    adds.push(result);
                }
            }
        }
        if adds.iter().all(|x| nums.contains(x)) {
            break;
        }
        for num in adds {
            nums.insert(num);
        }
    }
    nums.iter().sum()
}

pub fn print_solution() {
    let file = std::fs::read_to_string("inputs/5.in").unwrap();
    let buttons = parse(&file);
    let pt1 = solve_pt1(&buttons);
    let pt2 = solve_pt2(&buttons);
    println!("Part 1: {pt1}");
    println!("Part 2: {pt2}");
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_INPUT: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

    #[test]
    fn test_pt1() {
        assert_eq!(solve_pt1(&parse(&TEST_INPUT)), 4268);
    }

    #[test]
    fn test_pt2() {
        assert_eq!(solve_pt2(&parse(&TEST_INPUT)), 35332647);
    }
}
