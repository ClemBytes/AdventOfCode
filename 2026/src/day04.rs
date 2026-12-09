use std::fs;

#[test]
fn test() {
    run();
}

pub fn run() {
    println!("------- DAY04 -------");
    let example = fs::read_to_string("examples/example_day04").expect("Unable to read input!");
    let example = parse(&example);
    let input = fs::read_to_string("inputs/input_day04").expect("Unable to read input!");
    let input = parse(&input);

    day04_part1(&example, &input);
    day04_part2(&example, &input);
}

#[derive(Debug)]
enum Colors {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
    Unknown,
}

fn parse(raw_input: &str) -> Vec<Vec<Colors>> {
    let mut barcodes: Vec<Vec<Colors>> = vec![];
    for line in raw_input.lines() {
        let mut barcode: Vec<Colors> = vec![];
        for c in line.chars() {
            let instruction = match c {
                'r' => Colors::Red,
                'o' => Colors::Orange,
                'y' => Colors::Yellow,
                'g' => Colors::Green,
                'b' => Colors::Blue,
                'v' => Colors::Violet,
                '?' => Colors::Unknown,
                other => panic!("Unknown instruction '{}'", other),
            };
            barcode.push(instruction);
        }
        barcodes.push(barcode);
    }
    barcodes
}

fn nb_required_instructions(_barcode: &Vec<Colors>) -> usize {
    let mut nb = 0;
    // TODO
    nb
}

fn solve_part1(barcodes: &Vec<Vec<Colors>>) -> usize {
    let mut total = 0;
    for barcode in barcodes {
        total += nb_required_instructions(&barcode);
    }
    total
}

fn day04_part1(example: &Vec<Vec<Colors>>, _input: &Vec<Vec<Colors>>) {
    // Exemple tests
    assert_eq!(nb_required_instructions(&example[0]), 3);
    assert_eq!(nb_required_instructions(&example[1]), 2);
    assert_eq!(nb_required_instructions(&example[2]), 5);
    assert_eq!(nb_required_instructions(&example[3]), 4);
    assert_eq!(nb_required_instructions(&example[4]), 1);
    assert_eq!(nb_required_instructions(&example[5]), 1);
    assert_eq!(solve_part1(example), 16);
    println!("Example OK");

    // Solve puzzle
    // let res = 
    // println!("Result part 1: {res}");
    // assert_eq!(res, );
    // println!("> DAY04 - part 1: OK!");
}

fn day04_part2(_example: &Vec<Vec<Colors>>, _input: &Vec<Vec<Colors>>) {
    println!("TODO - part2");
    // Exemple tests
    // assert_eq!(, 0);
    // println!("Example OK");

    // Solve puzzle
    // let res = 
    // println!("Result part 2: {res}");
    // assert_eq!(res, );
    // println!("> DAY04 - part 2: OK!");
}
