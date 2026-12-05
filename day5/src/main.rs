mod command;

use command::Command;
use std::collections::HashSet;
use std::fs::File;
use std::io::Read;

fn main() {
    let data = read_input("resources/data.txt");
    let mut res = part1(&data);
    println!("Part 1: {res}");
    res = part2(&data);
    println!("Part 2: {res}");
}

fn read_input(filename: &str) -> Vec<String> {
    let mut f = File::open(filename).unwrap();
    let mut buf = String::new();
    f.read_to_string(&mut buf).unwrap();
    buf.split(" ").map(|s| s.to_string()).collect()
}

fn can_start_with(command: &Command) -> bool {
    match command {
        Command::Append(_x) => true,
        Command::Replace(x, _y) => x.eq(&'0'),
        _ => false,
    }
}

fn part1(data: &Vec<String>) -> usize {
    let commands: Vec<Command> = data.iter().map(|s| Command::new(s)).collect();
    let mut results: HashSet<String> = HashSet::new();
    let starts: Vec<&Command> = commands.iter().filter(|x| can_start_with(*x)).collect();
    for first in starts.iter() {
        for second in commands.iter() {
            for third in commands.iter() {
                let input = "0".to_string();
                let mut out = first.apply(&input);
                out = second.apply(&out);
                out = third.apply(&out);
                results.insert(out);
            }
        }
    }
    results
        .iter()
        .map(|x| x.parse::<usize>().unwrap())
        .reduce(|a, b| a + b)
        .unwrap()
}

fn part2(data: &Vec<String>) -> usize {
    let commands: Vec<Command> = data.iter().map(|s| Command::new(s)).collect();
    let mut results: HashSet<String> = HashSet::new();
    recurrent_calc(&commands, &mut results, &"0".to_string());
    results
        .iter()
        .map(|x| x.parse::<usize>().unwrap())
        .reduce(|a, b| a + b)
        .unwrap()
}

fn recurrent_calc(commands: &Vec<Command>, found_numbers: &mut HashSet<String>, number: &String) {
    for i in commands.iter() {
        let new_number = i.apply(number);
        if new_number.len() > 4 {
            continue;
        }
        if found_numbers.contains(&new_number) {
            continue;
        }
        found_numbers.insert(new_number.clone());
        recurrent_calc(commands, found_numbers, &new_number);
    }
}

#[test]
fn test_part1() {
    assert_eq!(part1(&read_input("resources/test1.txt")), 4268);
}

#[test]
fn test_part2() {
    assert_eq!(part2(&read_input("resources/test2.txt")), 35332647);
}
