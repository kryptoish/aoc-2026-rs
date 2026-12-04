const INPUT: &str = include_str!("../../inputs/day03.txt");

fn part1(input: &str) -> i32 {
    let mut squares = 0;
    // vec(vec) grid now easy access
    let grid: Vec<Vec<u8>> = input.lines().map(|lines| lines.as_bytes().to_vec()).collect();

    let rows = grid.len();
    let cols = grid[0].len();

    // brute for for life
    for i in 0..rows {
        for j in 0..cols {
            if grid[i][j] == b'#' {
                let n = j+1;
                for k in n..cols {
                    if grid[i][k] == b'#' {
                        let len = k - j;
                        let Some(top_row) = i.checked_sub(len) else { continue; };
                        if grid[top_row][k] != b'#' || grid[top_row][j] != b'#' {
                            continue;
                        }
                        squares += 1;
                    }
                }
            }
        } 
    }
    squares
}

// Just read part 2, Im cooked. 
// Prob just go through every pair of trees again and check distance
// then mirror to left and down to check or smth. Should cover all cases
// will do tmr 
fn part2(input: &str) -> i32 {
    0
}

fn main() {
    println!("Part 1: {}", part1(INPUT));
    println!("Part 2: {}", part2(INPUT));
}

// Might need tests for this one
#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "#.#.#.....#.#.#.....#.#.#";

    #[test]
    fn test_part1() {
        assert_eq!(part1(EXAMPLE), 5);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(EXAMPLE), 0);
    }
}
