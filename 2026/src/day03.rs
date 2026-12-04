use std::fs;

#[test]
fn test() {
    run();
}

pub fn run() {
    println!("------- DAY03 -------");
    let mut examples = vec![];
    for i in 1..=10 {
        let file_path = format!("examples/example_day03-{i}");
        let example = fs::read_to_string(file_path).expect("Unable to read input!");
        let example = parse(&example);
        examples.push(example);
    }

    let input = fs::read_to_string("inputs/input_day03").expect("Unable to read input!");
    let input = parse(&input);

    day03_part1(&examples, &input);
    day03_part2(&examples, &input);
}

fn parse(raw_input: &str) -> Vec<Vec<bool>> {
    let mut grid: Vec<Vec<bool>> = vec![];
    for raw_line in raw_input.lines() {
        let mut line: Vec<bool> = vec![];
        for e in raw_line.chars() {
            if e == '.' {
                line.push(false);
            } else if e == '#' {
                line.push(true);
            } else {
                unreachable!("Unknown character: '{e}'");
            }
        }
        grid.push(line);
    }
    grid
}

fn count_squares(map: &[Vec<bool>]) -> u32 {
    let mut nb_squares = 0;
    let size = map.len();
    assert!(map[0].len() == size);

    for (i, line) in map.iter().enumerate() {
        if i == size - 1 {
            continue;
        }
        for (j, is_tree) in line.iter().enumerate() {
            if j == size - 1 {
                continue;
            }
            if *is_tree {
                for delta in 1..(size - j.max(i)) {
                    if map[i][j + delta] && map[i + delta][j] && map[i + delta][j + delta] {
                        nb_squares += 1;
                    }
                }
            }
        }
    }

    nb_squares
}

fn day03_part1(examples: &[Vec<Vec<bool>>], input: &[Vec<bool>]) {
    // Exemple tests
    assert_eq!(count_squares(&examples[0]), 1);
    assert_eq!(count_squares(&examples[1]), 1);
    assert_eq!(count_squares(&examples[2]), 1);
    assert_eq!(count_squares(&examples[3]), 1);
    assert_eq!(count_squares(&examples[4]), 2);
    assert_eq!(count_squares(&examples[5]), 2);
    assert_eq!(count_squares(&examples[6]), 2);
    assert_eq!(count_squares(&examples[7]), 2);
    assert_eq!(count_squares(&examples[8]), 5);
    assert_eq!(count_squares(&examples[9]), 30);

    // Solve puzzle
    let res = count_squares(input);
    println!("Result part 1: {res}");
    assert_eq!(res, 340);
    println!("> DAY03 - part 1: OK!");
}

fn day03_part2(_examples: &[Vec<Vec<bool>>], _input: &[Vec<bool>]) {
    println!("TODO - part2");
    // Exemple tests
    // assert_eq!(, 0);
    // println!("Example OK");

    // Solve puzzle
    // let res =
    // println!("Result part 2: {res}");
    // assert_eq!(res, );
    // println!("> DAY03 - part 2: OK!");
}
