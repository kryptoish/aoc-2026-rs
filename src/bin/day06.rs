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

// same thing above but stores the distance of certain nodes from a desired node in this case 2026
fn bfs_distances(adj: &HashMap<i32, Vec<i32>>, start: i32) -> HashMap<i32, i32> {
    let mut dists = HashMap::new();
    let mut queue = VecDeque::new();

    dists.insert(start, 0);
    queue.push_back((start, 0));

    while let Some((curr, d)) = queue.pop_front() {
        if let Some(neighbors) = adj.get(&curr) {
            for &next in neighbors {
                if !dists.contains_key(&next) {
                    dists.insert(next, d + 1);
                    queue.push_back((next, d + 1));
                }
            }
        }
    }
    dists
}

fn part2(input: &str) -> Vec<(i32, i32)> {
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
    
    // simply find the dist of 1-3 from 2026 then just calc the dist from there
    let dist_f_2026 = bfs_distances(&adj, 2026);
    let d1 = dist_f_2026[&1];
    let d2 = dist_f_2026[&2];
    let d3 = dist_f_2026[&3];
    let p1 = (47, 30);
    let p2 = (29, 59);
    let p3 = (56, 35);

    let mut valid = Vec::new(); //nvm imma brute all valid ones
    for dx in -d1..=d1 {
        let rem = d1 - dx.abs();
        let dys = if rem == 0 { vec![0] } else { vec![-rem, rem] };
        for dy in dys {
            let x = p1.0 + dx;
            let y = p1.1 + dy;

            let dist_to_p2 = (x - p2.0).abs() + (y - p2.1).abs();
            let dist_to_p3 = (x - p3.0).abs() + (y - p3.1).abs();

            //triangulation and dat
            // |x - 47| + |y - 30| = d1
            // and so on for d2 & d3 

            if dist_to_p2 == d2 && dist_to_p3 == d3 {
                valid.push((x, y));
            }
        }
    }
    valid // the answer for me was (46, 37) not the other three possible coords
}

fn main() {
    println!("Part 1: {}", part1(INPUT));
    println!("Part 2: {:?}", part2(INPUT));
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
