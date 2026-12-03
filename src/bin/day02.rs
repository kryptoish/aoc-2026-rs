const INPUT: &str = include_str!("../../inputs/day02.txt");

fn part1(input: &str) -> i32 {
    let mut dist = 0;
    let mut prev = 0;
    for curr_char in input.trim().chars() {
        let num = match curr_char {
            'r' => 0,
            'o' => 1,
            'y' => 2,
            'g' => 3,
            'b' => 4,
            'v' => 5,
            _ => unreachable!("oh no"),
        };

        if num == prev {
            dist += 6;
        }
        else {
            let curr_dist = num - prev;
            if curr_dist < 0 {
                dist += curr_dist + 6;
            }
            else {
                dist += curr_dist;
            }
            prev = num;
        }
    }
    dist
}

fn part2(input: &str) -> i32 {
    0
}

fn main() {
    println!("Part 1: {}", part1(INPUT));
    println!("Part 2: {}", part2(INPUT));
}
