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
    let mut freq = [0; 6];
    let mut max_dist = 0;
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
        freq[num] += 1;
    }

    if freq[0] > 0 {
        max_dist += 6 * freq[0];
    }

    let mut jump = 5;
    for curr_freq in (1..freq.len()).rev() {
        if freq[curr_freq] > 0 {
            max_dist += (freq[curr_freq] - 1) * 6;
            max_dist += jump;
            jump = 5;
        }
        else {
            jump -= 1;
        }

    }
    max_dist
}

fn main() {
    println!("Part 1: {}", part1(INPUT));
    println!("Part 2: {}", part2(INPUT));
}
