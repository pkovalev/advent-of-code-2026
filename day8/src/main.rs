use std::fs::File;
use std::io::Read;

struct Data {
    seed: String,
    start: usize,
    len: usize,
}

fn main() {
    let data = read_input("resources/data.txt");
    let mut res = part1(&data);
    println!("Part 1: {res}");
    res = part2(&data);
    println!("Part 2: {res}");
}

fn read_input(filename: &str) -> Data {
    let mut f = File::open(filename).unwrap();
    let mut buf = String::new();
    f.read_to_string(&mut buf).unwrap();
    let lines: Vec<String> = buf.lines().map(|x| x.to_string()).collect();
    let seed: Vec<&str> = lines[0].split(": ").collect();
    let from: Vec<&str> = lines[1].split(": ").collect();
    let len: Vec<&str> = lines[2].split(": ").collect();
    Data {
        seed: seed.get(1).unwrap().to_string(),
        start: from.get(1).unwrap().parse().unwrap(),
        len: len.get(1).unwrap().parse().unwrap(),
    }
}

fn get_next(input: &String, step: usize) -> String {
    let mut out = input.to_string();
    let addition: String = input[step - 1..step * 2 - 1].chars().rev().collect();
    out += addition.as_str();
    out
}

fn part1(data: &Data) -> String {
    let mut long_string = data.seed.clone();
    let mut step: usize = 1;
    while long_string.len() < data.start + data.len + 1 {
        long_string = get_next(&long_string, step);
        step += 1;
    }
    long_string[data.start - 1..data.start - 1 + data.len].to_string()
}

fn get_previous_index(index: usize, seed_len: usize) -> usize {
    let mut estimated_step: usize = (index - seed_len).isqrt();
    let mut len = (estimated_step * (estimated_step + 1)) / 2 + seed_len;

    while len < index {
        estimated_step += 1;
        len = (estimated_step * (estimated_step + 1)) / 2 + seed_len;
    }

    let position_in_block = estimated_step - (len - index);
    2 * estimated_step - position_in_block
}
fn part2(data: &Data) -> String {
    let new_start = 100000000000000 + data.start;
    let chars: Vec<char> = data.seed.chars().collect();
    let mut result: Vec<char> = Vec::new();
    for char_index in new_start..new_start + data.len {
        let mut mapped_to_index = get_previous_index(char_index, data.seed.len());
        while mapped_to_index > data.seed.len() {
            mapped_to_index = get_previous_index(mapped_to_index, data.seed.len());
        }
        result.push(chars[mapped_to_index - 1]);
    }
    result.iter().collect()
}

#[test]
fn test_part1() {
    assert_eq!(part1(&read_input("resources/test1.txt")), "dceacbed");
}

#[test]
fn test_part2() {
    assert_eq!(part2(&read_input("resources/test2.txt")), "edebcaac");
}
