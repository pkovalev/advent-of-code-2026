use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::io::Read;

fn main() {
    let data = read_input("resources/data.txt");
    let mut res = part1(&data);
    println!("Part 1: {res}");
    res = part2(&data);
    println!("Part 2: {res}");
}

fn read_input(filename: &str) -> String {
    let mut f = File::open(filename).unwrap();
    let mut buf = String::new();
    f.read_to_string(&mut buf).unwrap();
    buf
}

fn generate_distances() -> HashMap<String, i8> {
    let colors: [(char, i8); 6] = [
        ('r', 0),
        ('o', 1),
        ('y', 2),
        ('g', 3),
        ('b', 4),
        ('v', 5),
    ];
    let mut map: HashMap<String, i8> = HashMap::new();
    for color1 in colors {
        for color2 in colors {
            let mut distance = color2.1 - color1.1;
            if distance <=0 {
                distance += colors.len() as i8;
           }
            map.insert(get_key(color1.0, color2.0), distance);
        }
    }
    map
}
fn part1(data: &String) -> usize {
    let chars: Vec<char> = data.chars().collect();
    let map = generate_distances();
    let mut counter: usize = 0;
    let mut cell = 'r';
    for c in chars {
        counter += *map.get(&get_key(cell, c)).unwrap() as usize;
        cell = c;
    }
    counter
}

fn part2(data: &String) -> usize {
    let chars: Vec<char> = data.chars().collect();
    let mut chars_count: HashMap<char, u32> = HashMap::new();
    for c in chars {
        if chars_count.contains_key(&c) {
            *chars_count.get_mut(&c).unwrap() += 1;
        } else {
            chars_count.insert(c, 1);
        }
    }
    let mut available_chars: HashSet<char> = chars_count.keys().map(|k| *k).collect();
    let mut cell = 'r';
    let distance_map = generate_distances();
    let mut steps: usize = 0;
    while available_chars.len() > 0 {
        let next_char = get_furthest(&cell, &available_chars, &distance_map).unwrap();
        // Steps to the next char + steps between same chars
        steps +=
            *distance_map.get(&get_key(cell, next_char)).unwrap() as usize
                + ((*chars_count.get(&next_char).unwrap() as usize - 1) * 6);
        cell = next_char;
        available_chars.remove(&next_char);
    }
    steps
}

fn get_furthest(start: &char, available: &HashSet<char>, distances_map: &HashMap<String, i8>) -> Option<char> {
    let mut furthest: i8 = 0;
    let mut furthest_char: Option<char> = None;
    for c in available {
        let distance = *distances_map.get(&get_key(*start, *c)).unwrap();
        if distance > furthest {
            furthest = distance;
            furthest_char = Some(*c);
        }
    }
    furthest_char
}

fn get_key(c1: char, c2: char) -> String {
    let mut s = String::new();
    s.push(c1);
    s.push(c2);
    s
}

#[test]
fn test_part1() {
    assert_eq!(part1(&read_input("resources/test.txt")), 11);
}

#[test]
fn test_part2() {
    assert_eq!(part2(&read_input("resources/test2.txt")), 33);
}
