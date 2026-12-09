use std::collections::HashMap;

#[derive(Debug)]
enum Instruction {
    At(isize, isize),
    From(isize, isize, String),
    Between(String, String),
}

fn parse(input: &str) -> HashMap<String, Instruction> {
    let mut instructions: HashMap<String, Instruction> = HashMap::new();
    for line in input.split("\n") {
        let pair = match line.split_whitespace().collect::<Vec<&str>>().as_slice() {
            [a, "is", "at", pair] => {
                let (x, y) = pair.split_once(",").unwrap();
                Some((
                    a.to_string(),
                    Instruction::At(x.parse().unwrap(), y.parse().unwrap()),
                ))
            }
            [a, "is", pair, "from", b] => {
                let (dx, dy) = pair.split_once(",").unwrap();
                Some((
                    a.to_string(),
                    Instruction::From(dx.parse().unwrap(), dy.parse().unwrap(), b.to_string()),
                ))
            }
            [a, "is", "between", b, "and", c] => Some((
                a.to_string(),
                Instruction::Between(b.to_string(), c.to_string()),
            )),
            _ => None,
        };
        if let Some((key, val)) = pair {
            instructions.insert(key, val);
        }
    }
    instructions
}

fn get_value(instructions: &HashMap<String, Instruction>, a: String) -> Option<(isize, isize)> {
    match instructions.get(&a) {
        Some(Instruction::At(x, y)) => Some((*x, *y)),
        Some(Instruction::From(dx, dy, b)) => {
            // println!("{a} is {dx},{dy} from {b}");
            match get_value(instructions, b.to_string()) {
                Some((bx, by)) => Some((bx + dx, by + dy)),
                None => None,
            }
        }
        Some(Instruction::Between(b, c)) => {
            // println!("{a} is between {b} and {c}");
            if let Some((bx, by)) = get_value(instructions, b.to_string())
                && let Some((cx, cy)) = get_value(instructions, c.to_string())
            {
                Some(((bx + cx) / 2, (by + cy) / 2))
            } else {
                None
            }
        }
        None => {
            // println!("No instructions found for {a}");
            None
        }
    }
}

fn solve_pt1(input: &str) -> String {
    let instructions = parse(input);
    let (shovel_x, shovel_y) = get_value(&instructions, "SHOVEL".to_string()).unwrap();
    format!("{shovel_x},{shovel_y}")
}

fn solve_pt2(input: &str) -> String {
    let instructions = parse(input);
    // need to add more instructions, but which one.
    // Say A is between B and C but there's no instructions for B, only
    // D is x,y from B
    // E is m,n from B
    // Then we could add either of (no dup keys in the map)
    // B is -x,-y from D
    // B is -m,-n from E
    if let Some((x_x, x_y)) = get_value(&instructions, "X".to_string()) {
        format!("{x_x},{x_y}")
    } else {
        format!("No solution found")
    }
}

pub fn print_solution() {
    let file = std::fs::read_to_string("inputs/7.in").unwrap();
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
        const TEST_INPUT: &str = "A is at 10606,13707
        B is +17,-161 from A
        C is -91,+60 from D
        E is at 10379,13888
        G is +0,-0 from H
        SHOVEL is between F and C
        F is at 9960,13817
        D is between E and B";
        assert_eq!(solve_pt1(&TEST_INPUT), "10185,13797");
    }
}
