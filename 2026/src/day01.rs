use std::collections::HashMap;
use std::fs;

#[test]
fn test() {
    run();
}

pub fn run() {
    println!("------- DAY01 -------");
    let example = fs::read_to_string("examples/example_day01").expect("Unable to read input!");
    let example: Vec<u32> = example.lines().map(|i| i.parse().unwrap()).collect();
    let input = fs::read_to_string("inputs/input_day01").expect("Unable to read input!");
    let input: Vec<u32> = input.lines().map(|i| i.parse().unwrap()).collect();

    day01_part1(&example, &input);
    day01_part2(&example, &input);
}

fn count_ids(input: &[u32]) -> HashMap<u32, u32> {
    let mut ids_counts: HashMap<u32, u32> = HashMap::new();
    for id in input {
        let count = ids_counts.entry(*id).or_insert(0);
        *count += 1;
    }
    ids_counts
}

fn get_most_frequent_ids_product(input: &[u32], nb: usize, most_frequent: bool) -> u32 {
    let ids_counts = count_ids(input);
    let mut ids_counts_list: Vec<(u32, u32)> = vec![];
    for (id, count) in ids_counts.iter() {
        ids_counts_list.push((*count, *id));
    }
    ids_counts_list.sort();
    if most_frequent {
        ids_counts_list.reverse();
    }
    let mut product = 1;
    for count_id in ids_counts_list.iter().take(nb) {
        product *= count_id.1;
    }
    product
}

fn day01_part1(example: &[u32], input: &[u32]) {
    // Exemple tests
    assert_eq!(get_most_frequent_ids_product(example, 3, true), 186276);
    println!("Example OK");

    // Solve puzzle
    let res = get_most_frequent_ids_product(input, 3, true);
    println!("Result part 1: {res}");
    assert_eq!(res, 76923790);
    println!("> DAY01 - part 1: OK!");
}

fn day01_part2(example: &[u32], input: &[u32]) {
    // Exemple tests
    assert_eq!(get_most_frequent_ids_product(example, 3, false), 193050);
    println!("Example OK");

    // Solve puzzle
    let res = get_most_frequent_ids_product(input, 3, false);
    println!("Result part 2: {res}");
    assert_eq!(res, 117046800);
    println!("> DAY01 - part 2: OK!");
}
