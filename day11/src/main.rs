use regex::{Captures, Regex};
use std::collections::HashSet;
use std::fs::File;
use std::io::Read;

fn main() {
    let data = read_input("resources/data.txt");
    let res = part1(data.clone());
    println!("Part 1: {res}");
    let res2 = part2(data);
    println!("Part 2: {res2}");
}

fn read_input(filename: &str) -> Vec<String> {
    let mut f = File::open(filename).unwrap();
    let mut buf = String::new();
    f.read_to_string(&mut buf).unwrap();
    buf.lines().map(|x| x.to_string()).collect()
}

fn part1(data: Vec<String>) -> isize {
    let parser = Regex::new(
        r"acc = (?<first>\S+) (?<op>[+-]) (?<second>\S+)( if acc (?<comp>[><]) (?<condition>\S+))?",
    )
    .unwrap();
    let mut acc: isize = 2026;
    for line in data.iter() {
        let captures = parser.captures(line).unwrap();
        let delta: isize;
        let op_acc: isize;
        let op_delta: isize;
        let op: &str = captures.name("op").unwrap().as_str();

        if captures.name("first").unwrap().as_str().contains("acc") {
            op_acc = 1;
            op_delta = if op == "+" { 1 } else { -1 };
            delta = captures.name("second").unwrap().as_str().parse().unwrap();
        } else {
            op_delta = 1;
            op_acc = if op == "+" { 1 } else { -1 };
            delta = captures.name("first").unwrap().as_str().parse().unwrap();
        }

        let mut apply: bool = true;
        if captures.name("comp").is_some() {
            let comp_to: isize = captures
                .name("condition")
                .unwrap()
                .as_str()
                .parse()
                .unwrap();
            if captures.name("comp").unwrap().as_str() == ">" {
                apply = acc > comp_to;
            } else {
                apply = acc < comp_to;
            }
        }

        if apply {
            acc = acc * op_acc + delta * op_delta;
        }
    }
    acc
}

fn get_next(input: &HashSet<isize>, captures: &Captures) -> HashSet<isize> {
    let mut result = HashSet::new();
    let delta: isize;
    let op_acc: isize;
    let op_delta: isize;
    let op: &str = captures.name("op").unwrap().as_str();

    if captures.name("first").unwrap().as_str().contains("acc") {
        op_acc = 1;
        op_delta = if op == "+" { 1 } else { -1 };
        delta = captures.name("second").unwrap().as_str().parse().unwrap();
    } else {
        op_delta = 1;
        op_acc = if op == "+" { 1 } else { -1 };
        delta = captures.name("first").unwrap().as_str().parse().unwrap();
    }

    for item in input {
        let new_val = (*item - delta * op_delta) * op_acc;
        if captures.name("comp").is_some() {
            let comp_to: isize = captures
                .name("condition")
                .unwrap()
                .as_str()
                .parse()
                .unwrap();
            if captures.name("comp").unwrap().as_str() == ">" {
                if new_val > comp_to {
                    result.insert(new_val);
                }
                if *item <= comp_to {
                    result.insert(*item);
                }
            } else {
                if new_val < comp_to {
                    result.insert(new_val);
                }
                if *item >= comp_to {
                    result.insert(*item);
                }
            }
        } else {
            result.insert(new_val);
        }
    }

    result
}

fn part2(data: Vec<String>) -> usize {
    let re = Regex::new(
        r"acc = (?<first>\S+) (?<op>[+-]) (?<second>\S+)( if acc (?<comp>[><]) (?<condition>\S+))?",
    )
    .unwrap();
    let mut numbers: HashSet<isize> = HashSet::new();
    numbers.insert(2026);
    for (i, line) in data.iter().enumerate().rev() {
        numbers = get_next(&numbers, &re.captures(line).unwrap());
        println!("Lines left: {i}, found {}", numbers.len());
    }
    numbers.len()
}

#[test]
fn test_part1() {
    assert_eq!(part1(read_input("resources/test1.txt")), 3545);
}

#[test]
fn test_part2() {
    assert_eq!(part2(read_input("resources/test1.txt")), 40);
}
