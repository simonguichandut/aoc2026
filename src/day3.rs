fn grid(input: &str) -> Vec<Vec<char>> {
    input
        .split("\n")
        .map(|line| line.chars().collect())
        .collect()
}

fn solve_pt1(input: &str) -> usize {
    let grid = grid(input);
    let mut num = 0;
    let n = grid.len();
    for (r, line) in grid.clone().into_iter().enumerate() {
        for (c1, ch1) in line.clone().into_iter().take(n - 1).enumerate() {
            if ch1 == '#' {
                for (c2, ch2) in line.clone().into_iter().enumerate().skip(c1 + 1) {
                    if ch2 == '#' {
                        let w = c2 - c1;
                        if r + w < n && grid[r + w][c1] == '#' && grid[r + w][c2] == '#' {
                            num += 1;
                        }
                    }
                }
            }
        }
    }
    num
}

fn solve_pt2(input: &str) -> usize {
    let grid = grid(input);
    let mut num = 0;
    let n = grid.len();
    for (r1, line1) in grid.clone().into_iter().enumerate() {
        for (c1, ch1) in line1.clone().into_iter().take(n - 1).enumerate() {
            if ch1 == '#' {
                for (r2, line2) in grid.clone().into_iter().enumerate().skip(r1) {
                    for (c2, ch2) in line2.clone().into_iter().enumerate().skip(c1 + 1) {
                        if ch2 == '#' {
                            let (dr, dc) = (r2 - r1, c2 - c1);
                            if r1 + dc < n
                                && c1 as isize - dr as isize >= 0
                                && grid[r1 + dc][c1 - dr] == '#'
                                && r1 + dr + dc < n
                                && grid[r1 + dr + dc][c1 - dr + dc] == '#'
                            {
                                num += 1;
                            }
                        }
                    }
                }
            }
        }
    }
    num
}

pub fn print_solution() {
    let file = std::fs::read_to_string("inputs/3.in").unwrap();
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
        assert_eq!(solve_pt1("#...#\n.....\n.....\n.....\n#...#"), 1);
        assert_eq!(solve_pt1("#.#.#\n.....\n#.#.#\n.....\n#.#.#"), 5);
        assert_eq!(solve_pt1("#####\n#####\n#####\n#####\n#####"), 30);
    }

    #[test]
    fn test_pt2() {
        assert_eq!(solve_pt2(".#...\n....#\n.....\n#....\n...#."), 1);
        assert_eq!(solve_pt2("#.###\n.##.#\n##.##\n.#.#.\n.##.#"), 5);
        assert_eq!(
            solve_pt2("#######\n#######\n#######\n#######\n#######\n#######\n#######"),
            196
        );
    }
}
