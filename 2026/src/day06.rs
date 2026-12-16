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
            grid[0][1] = *it.next().unwrap();
            grid[1][0] = *it.next().unwrap();
        }
    }

    // Fill first line
    for j in 1..square_size - 1 {
        let connected_to = connexions.get(&grid[0][j]).unwrap();
        let mut it = connected_to.into_iter();
        loop {
            let val = it.next().unwrap();
            if *val == grid[0][j - 1] {
                continue;
            }
            let next_connected_to = connexions.get(val).unwrap();
            if next_connected_to.len() == 4 {
                continue;
            }
            grid[0][j + 1] = *val;
            break;
        }
    }

    // Fill first column
    for i in 1..square_size - 1 {
        let connected_to = connexions.get(&grid[i][0]).unwrap();
        let mut it = connected_to.into_iter();
        loop {
            let val = it.next().unwrap();
            if *val == grid[i - 1][0] {
                continue;
            }
            let next_connected_to = connexions.get(val).unwrap();
            if next_connected_to.len() == 4 {
                continue;
            }
            grid[i + 1][0] = *val;
            break;
        }
    }

    // Fill the rest
    for i in 1..square_size {
        for j in 1..square_size {
            let up_val = grid[i - 1][j];
            let up_connected_to = connexions.get(&up_val).unwrap();
            let left_val = grid[i][j - 1];
            let left_connected_to = connexions.get(&left_val).unwrap();

            let mut intersection = up_connected_to.intersection(&left_connected_to);
            let mut val = intersection.next().unwrap();
            if *val == grid[i - 1][j - 1] {
                val = intersection.next().unwrap();
            }
            grid[i][j] = *val;
        }
    }

    grid
}

fn get_grid_center(grid: Vec<Vec<u32>>) -> u32 {
    let center = grid.len() / 2;
    grid[center][center]
}

fn other_possible_coordinates(grid_size: usize, coordinates: (usize, usize)) -> Vec<(usize, usize)> {
    let (i, j) = coordinates;
    let mut other_coordinates = vec![];

    // Rotate once indirect
    other_coordinates.push(());

    other_coordinates
}

fn day06_part1(example: &HashMap<u32, HashSet<u32>>, input: &HashMap<u32, HashSet<u32>>) {
    // Exemple tests
    assert_eq!(get_grid_center(build_grid(example)), 6);

    // Solve puzzle
    let res = get_grid_center(build_grid(input));
    println!("Result part 1: {res}");
    assert_eq!(res, 1282);
    println!("> DAY06 - part 1: OK!");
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
