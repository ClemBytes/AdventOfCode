use std::collections::HashMap;
use std::fs;

#[test]
fn test() {
    run();
}

pub fn run() {
    println!("------- DAY02 -------");
    let input = fs::read_to_string("inputs/input_day02").expect("Unable to read input!");
    let input = input
        .strip_suffix("\n")
        .unwrap()
        .chars()
        .collect::<Vec<char>>();
    let pattern: Vec<char> = "roygbv".to_string().chars().collect::<Vec<char>>();

    day02_part1(&input, &pattern);
    day02_part2(&input, &pattern);
}

fn travel_distance(program: &[char], pattern: &[char]) -> usize {
    let len_pattern = pattern.len();
    let mut pattern_to_pos: HashMap<char, usize> = HashMap::new();
    for (i, e) in pattern.iter().enumerate() {
        pattern_to_pos.insert(*e, i);
    }
    let mut dist = 0;
    let mut pos: usize = 0;
    for waypoint in program {
        let next_pos = *pattern_to_pos.get(waypoint).unwrap();
        if pos < next_pos {
            dist += next_pos - pos;
        } else if pos == next_pos {
            dist += len_pattern;
        } else {
            dist += len_pattern - pos + next_pos;
        }
        pos = next_pos;
    }
    dist
}

fn rearranged_travel_distance(program: &[char], pattern: &[char]) -> usize {
    let len_pattern = pattern.len();
    let mut pos_to_pattern: HashMap<usize, char> = HashMap::new();
    for (i, e) in pattern.iter().enumerate() {
        pos_to_pattern.insert(i, *e);
    }

    let mut instructions_counts: HashMap<char, usize> = HashMap::new();
    for e in program {
        let count = instructions_counts.entry(*e).or_insert(0);
        *count += 1;
    }

    let mut dist: usize = 0;
    let mut pos: usize = 0;
    let mut instruction: char = 'r';

    while !instructions_counts.is_empty() {
        if let Some(count) = instructions_counts.get_mut(&instruction) {
            *count -= 1;
            dist += len_pattern;
            if *count == 0 {
                instructions_counts.remove(&instruction);
            }
        } else {
            dist += len_pattern;
            loop {
                if pos == 0 {
                    pos = len_pattern - 1;
                } else {
                    pos -= 1;
                }
                instruction = *pos_to_pattern.get(&pos).unwrap();
                dist -= 1;
                if let Some(count) = instructions_counts.get_mut(&instruction) {
                    *count -= 1;
                    if *count == 0 {
                        instructions_counts.remove(&instruction);
                    }
                    break;
                }
            }
        }
    }

    dist
}

fn day02_part1(input: &[char], pattern: &[char]) {
    // Exemple tests
    let example: Vec<char> = "obbvb".to_string().chars().collect::<Vec<char>>();
    assert_eq!(travel_distance(&example, pattern), 16);
    let example: Vec<char> = "roygbv".to_string().chars().collect::<Vec<char>>();
    assert_eq!(travel_distance(&example, pattern), 11);
    let example: Vec<char> = "vbgyor".to_string().chars().collect::<Vec<char>>();
    assert_eq!(travel_distance(&example, pattern), 30);
    let example: Vec<char> = "vvvvvv".to_string().chars().collect::<Vec<char>>();
    assert_eq!(travel_distance(&example, pattern), 35);
    println!("Example OK");

    // Solve puzzle
    let res = travel_distance(input, pattern);
    println!("Result part 1: {res}");
    assert_eq!(res, 3564);
    println!("> DAY02 - part 1: OK!");
}

fn day02_part2(input: &[char], pattern: &[char]) {
    // Exemple tests
    let example: Vec<char> = "rybryb".to_string().chars().collect::<Vec<char>>();
    assert_eq!(rearranged_travel_distance(&example, pattern), 32);
    let example: Vec<char> = "vrvbvg".to_string().chars().collect::<Vec<char>>();
    assert_eq!(rearranged_travel_distance(&example, pattern), 33);
    let example: Vec<char> = "groovyyoyo".to_string().chars().collect::<Vec<char>>();
    assert_eq!(rearranged_travel_distance(&example, pattern), 55);
    let example: Vec<char> = "roygbvroygbvroygbv"
        .to_string()
        .chars()
        .collect::<Vec<char>>();
    assert_eq!(rearranged_travel_distance(&example, pattern), 103);
    println!("Example OK");

    // Solve puzzle
    let res = rearranged_travel_distance(input, pattern);
    println!("Result part 2: {res}");
    assert_eq!(res, 5713);
    println!("> DAY02 - part 2: OK!");
}
