use std::collections::{HashMap, HashSet, VecDeque};
const INPUT: &str = include_str!("../../inputs/day06.txt");

// make graph and connect, then find the center
// dist from every vert and take the max then find v with lowest
fn part1(input: &str) -> i32 {
    
    // parse all nodes and create a graph with them
    let mut adj: HashMap<i32, Vec<i32>> = HashMap::new();

    for line in input.lines().filter(|l| !l.trim().is_empty()) {
        let (left, right) = line.split_once('-').unwrap();
        let u: i32 = left.trim().parse().unwrap();

        for v_str in right.split(',') {
            let v: i32 = v_str.trim().parse().unwrap();
            adj.entry(u).or_default().push(v);
            adj.entry(v).or_default().push(u);
        }
    }

    let mut center = -1;
    let mut min_max_dist = i32::MAX;

    // just stole the algo icl
    for &start in adj.keys() {
        let mut visited = HashSet::new();
        let mut queue = VecDeque::new();
        let mut max_dist = 0;

        visited.insert(start);
        queue.push_back((start, 0));

        while let Some((curr, dist)) = queue.pop_front() {
            max_dist = max_dist.max(dist);

            if let Some(neighbors) = adj.get(&curr) {
                for &next in neighbors {
                    if visited.insert(next) {
                        queue.push_back((next, dist + 1));
                    }
                }
            }
        }

        if max_dist < min_max_dist {
            min_max_dist = max_dist;
            center = start;
        }
    }

    center
}

fn part2(input: &str) -> i32 {
    0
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
