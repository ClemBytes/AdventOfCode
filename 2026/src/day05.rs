use itertools::Itertools;
use std::collections::HashSet;
use std::fs;

#[test]
fn test() {
    run();
}

pub fn run() {
    println!("------- DAY05 -------");
    let example = fs::read_to_string("examples/example_day05").expect("Unable to read input!");
    let example = parse(&example);
    let input = fs::read_to_string("inputs/input_day05").expect("Unable to read input!");
    let input = parse(&input);

    day05_part1(&example, &input);
    day05_part2(&example, &input);
}

#[derive(Debug, PartialEq, Copy, Clone)]
enum Button {
    Append(u16),
    Multiply(u16),
    Divide(u16),
    Replace(u16, u16),
    Octal,
    Backspace,
}

fn parse(raw_input: &str) -> Vec<Button> {
    let raw_buttons: Vec<&str> = raw_input.strip_suffix("\n").unwrap().split(" ").collect();
    let mut buttons = vec![];
    for raw_button in raw_buttons {
        let mut button = raw_button;
        button = button.strip_suffix("]").unwrap();
        button = button.strip_prefix("[").unwrap();
        if button.contains("*") {
            button = button.strip_prefix("*").unwrap();
            let value: u16 = button.parse().unwrap();
            buttons.push(Button::Multiply(value));
        } else if button.contains("/") {
            button = button.strip_prefix("/").unwrap();
            let value: u16 = button.parse().unwrap();
            buttons.push(Button::Divide(value));
        } else if button.contains("->") {
            let (raw_a, raw_b) = button.split_once("->").unwrap();
            let a: u16 = raw_a.parse().unwrap();
            let b: u16 = raw_b.parse().unwrap();
            buttons.push(Button::Replace(a, b));
        } else if button.contains("oct") {
            buttons.push(Button::Octal);
        } else if button.contains("bksp") {
            buttons.push(Button::Backspace);
        } else {
            let value: u16 = button.parse().unwrap();
            buttons.push(Button::Append(value));
        }
    }
    buttons
}

fn apply(displayed_value: u16, button: Button) -> u16 {
    match button {
        Button::Append(value) => displayed_value * 10 + value,
        Button::Multiply(value) => displayed_value * value,
        Button::Divide(value) => displayed_value / value,
        Button::Replace(a, b) => {
            let mut string_displayed_value = displayed_value.to_string();
            let string_a = &a.to_string().to_owned();
            let string_b = &b.to_string().to_owned();
            string_displayed_value = string_displayed_value.replace(string_a, string_b);
            string_displayed_value.parse::<u16>().unwrap()
        }
        Button::Octal => {
            let string_octal = format!("{displayed_value:o}");
            string_octal.parse::<u16>().unwrap()
        }
        Button::Backspace => displayed_value / 10,
    }
}

fn sum_reachable_numbers(buttons: &[Button]) -> u16 {
    let mut reachable_numbers: HashSet<u16> = HashSet::new();
    reachable_numbers.insert(0);
    let combinations = buttons.iter().combinations_with_replacement(3);
    for combination in combinations {
        let permutations = combination.into_iter().permutations(3);
        for permutation in permutations {
            let mut val = 0;
            for button in permutation {
                val = apply(val, *button);
                reachable_numbers.insert(val);
            }
        }
    }
    reachable_numbers.into_iter().sum()
}

fn day05_part1(example: &[Button], input: &[Button]) {
    // Exemple tests
    assert_eq!(apply(0, Button::Append(3)), 3);
    assert_eq!(apply(3, Button::Append(3)), 33);
    assert_eq!(apply(0, Button::Multiply(11)), 0);
    assert_eq!(apply(123, Button::Multiply(11)), 1353);
    assert_eq!(apply(118, Button::Divide(7)), 16);
    assert_eq!(apply(16, Button::Divide(7)), 2);
    assert_eq!(apply(101, Button::Replace(1, 8)), 808);
    assert_eq!(apply(0, Button::Replace(0, 8)), 8);
    assert_eq!(apply(123, Button::Octal), 173);
    assert_eq!(apply(173, Button::Octal), 255);
    assert_eq!(apply(26, Button::Backspace), 2);
    assert_eq!(apply(2, Button::Backspace), 0);
    println!("Examples APPLY OK");
    assert_eq!(sum_reachable_numbers(example), 4268);
    println!("Example OK");

    // Solve puzzle
    let res = sum_reachable_numbers(input);
    println!("Result part 1: {res}");
    // assert_eq!(res, );
    // println!("> DAY05 - part 1: OK!");
}

fn day05_part2(_example: &[Button], _input: &[Button]) {
    println!("TODO - part2");
    // Exemple tests
    // assert_eq!(, 0);
    // println!("Example OK");

    // Solve puzzle
    // let res =
    // println!("Result part 2: {res}");
    // assert_eq!(res, );
    // println!("> DAY05 - part 2: OK!");
}
