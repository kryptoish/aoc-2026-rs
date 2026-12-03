use std::collections::HashMap;
use std::collections::BinaryHeap;
use std::cmp::Reverse;
const INPUT: &str = include_str!("../../inputs/day01.txt");

fn part1(input: &str) -> i64 {
    let mut map = HashMap::new();
    
    // Main implementation
    for num in input.lines().map(|line| line.parse::<i32>().unwrap()) {
        *map.entry(num).or_insert(1) += 1;
    }

    // get top 3
    let mut heap = BinaryHeap::with_capacity(4);

    for (key, val) in &map {
        heap.push((Reverse(val), key));
        if heap.len() > 3 {
            heap.pop();
        }
    }

    let top_3: Vec<i32> = heap.into_iter().map(|(_, &key)| key).collect();

    top_3.iter().map(|&x| x as i64).product()
}

fn part2(_input: &str) -> usize { 
    0
}

fn main() {
    println!("Part 1: {}", part1(INPUT));
    println!("Part 2: {}", part2(INPUT));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
";

    #[test]
    fn test_part1() {
        assert_eq!(part1(EXAMPLE), 0);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(EXAMPLE), 0);
    }
}
