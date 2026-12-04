use std::fs;

#[test]
fn test() {
    run();
}

pub fn run() {
    println!("------- DAY03 -------");
    let example = fs::read_to_string("inputs/example_day03").expect("Unable to read input!");
    let example = parse(&example);
    let input = fs::read_to_string("inputs/input_day03").expect("Unable to read input!");
    let input = parse(&input);

    day03_part1(&example, &input);
    day03_part2(&example, &input);
}

fn parse(raw_input: &str) -> Vec<_> {
    let mut yyy: Vec<_> = vec![];
    for _line in raw_input.lines() {
        // TODO
        // yyy.push(line);
    }
    yyy
}

fn day03_part1(_example: &[_], _input: &[_]) {
    println!("TODO - part1");
    // Exemple tests
    // assert_eq!(, 0);
    // println!("Example OK");

    // Solve puzzle
    // let res = 
    // println!("Result part 1: {res}");
    // assert_eq!(res, );
    // println!("> DAY03 - part 1: OK!");
}

fn day03_part2(_example: &[_], _input: &[_]) {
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
