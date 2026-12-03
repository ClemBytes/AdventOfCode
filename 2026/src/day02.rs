use std::fs;
use std::collections::HashMap;

#[test]
fn test() {
    run();
}

pub fn run() {
    println!("------- DAY02 -------");
    let input = fs::read_to_string("inputs/input_day02").expect("Unable to read input!");
    let input = input.strip_suffix("\n").unwrap().chars().collect::<Vec<char>>();
    let pattern: Vec<char> = "roygbv".to_string().chars().collect::<Vec<char>>();

    day02_part1(&input, &pattern);
    day02_part2(&input, &pattern);
}

fn travel_distance(program: &[char], pattern: &[char]) -> usize {
    let len_pattern = pattern.len() as usize;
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

fn day02_part2(_input: &[char], _pattern: &[char]) {
    println!("TODO - part2");
    // Exemple tests
    // assert_eq!(, 0);
    // println!("Example OK");

    // Solve puzzle
    // let res = 
    // println!("Result part 2: {res}");
    // assert_eq!(res, );
    // println!("> DAY02 - part 2: OK!");
}
