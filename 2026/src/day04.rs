use std::fs;

#[test]
fn test() {
    run();
}

pub fn run() {
    println!("------- DAY04 -------");
    let example1 = fs::read_to_string("examples/example_day04-1").expect("Unable to read input!");
    let example1 = parse(&example1);
    let example2 = fs::read_to_string("examples/example_day04-2").expect("Unable to read input!");
    let example2 = parse(&example2);
    let input = fs::read_to_string("inputs/input_day04").expect("Unable to read input!");
    let input = parse(&input);

    day04_part1(&example1, &input);
    day04_part2(&example2, &input);
}

#[derive(Debug, PartialEq, Copy, Clone)]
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

fn nb_required_instructions(barcode: &[Colors]) -> usize {
    let mut nb = 1;
    let barcode_len = barcode.len();
    while nb <= barcode_len {
        let mut ok = true;
        for i in 0..nb {
            let mut pos = i;
            let mut current = barcode[pos];
            while current == Colors::Unknown && i < barcode_len {
                pos += nb;
                if pos >= barcode_len {
                    break;
                }
                current = barcode[pos];
            }
            while pos < barcode_len {
                pos += nb;
                if pos >= barcode_len {
                    break;
                }
                if barcode[pos] != Colors::Unknown && barcode[pos] != current {
                    ok = false;
                    break;
                }
            }
        }
        if ok {
            break;
        }
        nb += 1;
    }
    nb
}

fn solve_part1(barcodes: &Vec<Vec<Colors>>) -> usize {
    let mut total = 0;
    for barcode in barcodes {
        total += nb_required_instructions(barcode);
    }
    total
}

fn day04_part1(example: &Vec<Vec<Colors>>, input: &Vec<Vec<Colors>>) {
    // Exemple tests
    assert_eq!(nb_required_instructions(&example[0]), 3);
    assert_eq!(nb_required_instructions(&example[1]), 2);
    assert_eq!(nb_required_instructions(&example[2]), 5);
    assert_eq!(nb_required_instructions(&example[3]), 4);
    assert_eq!(nb_required_instructions(&example[4]), 1);
    assert_eq!(nb_required_instructions(&example[5]), 1);
    assert_eq!(solve_part1(example), 16);

    // Solve puzzle
    let res = solve_part1(input);
    println!("Result part 1: {res}");
    assert_eq!(res, 7973);
    println!("> DAY04 - part 1: OK!");
}

fn solve_part2(barcodes: &Vec<Vec<Colors>>) -> usize {
    let mut concatenated: Vec<Colors> = vec![];
    for barcode in barcodes {
        concatenated.extend(barcode);
    }
    nb_required_instructions(&concatenated)
}

fn day04_part2(example: &Vec<Vec<Colors>>, input: &Vec<Vec<Colors>>) {
    // Exemple tests
    assert_eq!(solve_part2(example), 16);

    // Solve puzzle
    let res = solve_part2(input);
    println!("Result part 2: {res}");
    assert_eq!(res, 1919);
    println!("> DAY04 - part 2: OK!");
}
