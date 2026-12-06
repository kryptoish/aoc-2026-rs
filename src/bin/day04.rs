const INPUT: &str = include_str!("../../inputs/day04.txt");

fn part1(input: &str) -> i32 {
    let mut total_inst = 0;

    for line in input.lines() {
        let bytes: &[u8] = line.as_bytes();
        let len = bytes.len();
        // you trynna manipoolate me 
        // do a simple period check for shortest repeat substring
        let mut inst = 0;
        'period: for p in 1..=len {
            for r in 0..p {
                let mut expected: Option<u8> = None; // store the last repeating period in the index
                for i in (r..len).step_by(p) {
                    if bytes[i] == b'?' {
                        continue;
                    }
                    match expected {
                        None => expected = Some(bytes[i]),
                        Some(prev) if prev != bytes[i] => continue 'period, // jmp to line
                        _ => {}
                    }
                }
            }
            inst = p;
            break;
        }

        total_inst += inst;
    }
    total_inst.try_into().unwrap()
}

// Same method still works??
fn part2(input: &str) -> i32 {
    let bytes: Vec<u8> = input.bytes().filter(|&b| b != b'\n').collect();
    let len = bytes.len();

    let mut inst = 0;
    'period: for p in 1..=len {
        for r in 0..p {
            let mut expected: Option<u8> = None; // store the last repeating period in the index
            for i in (r..len).step_by(p) {
                if bytes[i] == b'?' {
                    continue;
                }
                match expected {
                    None => expected = Some(bytes[i]),
                    Some(prev) if prev != bytes[i] => continue 'period, // jmp to line
                    _ => {}
                }
            }
        }
        inst = p;
        break;
    }
    inst.try_into().unwrap()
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
