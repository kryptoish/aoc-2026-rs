use std::collections::HashSet;
use std::collections::VecDeque;

const INPUT: &str = include_str!("../../inputs/day05.txt");

fn part1(input: &str) -> i64 {
    // brute forcing time. my genius solution is O(n!) runtime
    let ops: Vec<&str> = input.split_whitespace().map(|s| s.trim_matches(&['[', ']'][..])).collect();
    let mut nums = HashSet::new();
    for &a in &ops {
        for &b in &ops {
            for &c in &ops {
                let num = apply(apply(apply(0, a), b), c);
                nums.insert(num);
            }
        }
    }
    nums.iter().sum()
}

fn apply(val: i64, op: &str) -> i64 {
    // literal button parsing instead of a general regex
    // [bksp] [0->3] [*6] [7] [oct] [*8] [1] [1->9] [/2]
    let next = match op {
        "7" => val * 10 + 7,
        "1" => val * 10 + 1,
        "*6" => val * 6,
        "*8" => val * 8,
        "/2" => val / 2,
        "0->3" => val.to_string().replace('0', "3").parse().unwrap_or(val),
        "1->9" => val.to_string().replace('1', "9").parse().unwrap_or(val),
        "oct"  => format!("{:o}", val).parse().unwrap_or(val),
        "bksp" => val / 10,
        _      => panic!("Unknown button: {op}"),
    };

    if next > 9999 {
        val
    }
    else {
        next
    }
}

// i assume bfs should work here where a button is a edge and num is node 
fn part2(input: &str) -> i64 {
    let ops: Vec<&str> = input.split_whitespace().map(|s| s.trim_matches(&['[', ']'][..])).collect();
    let mut visited = [false; 10_000];
    let mut queue = VecDeque::new();

    visited[0] = true;
    queue.push_back(0);

    while let Some(curr) = queue.pop_front() {
        for &op in &ops {
            let next = apply(curr, op);
            if !visited[next as usize] {
                visited[next as usize] = true;
                queue.push_back(next); //avoids cycles and once goes past 9999 goes back and does
                                       //another op and so forth
            }
        }
    }
    
    //sumnums
    visited.iter().enumerate()
        .filter_map(|(num, &seen)| if seen { Some(num as i64) } else {None})
        .sum()
}

fn main() {
    println!("Part 1: {}", part1(INPUT));
    println!("Part 2: {}", part2(INPUT));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "";

    #[test]
    fn test_part1() {
        assert_eq!(part1(EXAMPLE), 0);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(EXAMPLE), 0);
    }
}
