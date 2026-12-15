use std::fs;
use std::collections::{HashMap, HashSet};

#[test]
fn test() {
    run();
}

pub fn run() {
    println!("------- DAY06 -------");
    let example = fs::read_to_string("examples/example_day06").expect("Unable to read input!");
    let example = parse(&example);
    let input = fs::read_to_string("inputs/input_day06").expect("Unable to read input!");
    let input = parse(&input);

    day06_part1(&example, &input);
    day06_part2(&example, &input);
}

fn parse(raw_input: &str) -> HashMap<u32, HashSet<u32>> {
    let mut connexions: HashMap<u32, HashSet<u32>> = HashMap::new();
    for line in raw_input.lines() {
        let (start, ends) = line.split_once("-").unwrap();
        let start: u32 = start.parse().unwrap();
        let ends: Vec<&str> = ends.split(",").collect();
        for end in ends {
            let end: u32 = end.parse().unwrap();
            let connected_to = connexions.entry(start).or_insert(HashSet::new());
            connected_to.insert(end);
            let connected_to = connexions.entry(end).or_insert(HashSet::new());
            connected_to.insert(start);
        }
    }
    connexions
}

fn build_grid(connexions: &HashMap<u32, HashSet<u32>>) -> Vec<Vec<u32>> {
    let nb_ids = connexions.len();
    let square_size = nb_ids.isqrt();
    let mut used_values: HashSet<u32> = HashSet::new();

    // Initialize grid
    let mut grid = vec![];
    for _ in 0..square_size {
        let mut line = vec![];
        for _ in 0..square_size {
            line.push(0);
        }
        grid.push(line);
    }

    // Fill first corner
    for (id, connected_to) in connexions {
        if connected_to.len() == 2 {
            grid[0][0] = *id;
            used_values.insert(*id);
            let mut it = connected_to.into_iter();
            let val = it.next().unwrap();
            grid[0][1] = *val;
            used_values.insert(*val);
            let val = it.next().unwrap();
            grid[1][0] = *val;
            used_values.insert(*val);
        }
    }

    // Fill first line
    let mut current_id = grid[0][1];
    for j in 1..size {
        let connected_to = connexions.get(current_id).unwrap();
    }

    println!("{grid:?}");
    grid
}

fn day06_part1(example: &HashMap<u32, HashSet<u32>>, _input: &HashMap<u32, HashSet<u32>>) {
    build_grid(example);
    // Exemple tests
    // assert_eq!(, 0);
    // println!("Example OK");

    // Solve puzzle
    // let res = 
    // println!("Result part 1: {res}");
    // assert_eq!(res, );
    // println!("> DAY06 - part 1: OK!");
}

fn day06_part2(_example: &HashMap<u32, HashSet<u32>>, _input: &HashMap<u32, HashSet<u32>>) {
    println!("TODO - part2");
    // Exemple tests
    // assert_eq!(, 0);
    // println!("Example OK");

    // Solve puzzle
    // let res = 
    // println!("Result part 2: {res}");
    // assert_eq!(res, );
    // println!("> DAY06 - part 2: OK!");
}
