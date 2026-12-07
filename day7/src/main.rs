use std::collections::HashMap;
use std::fs::File;
use std::io::Read;
use regex::Regex;

struct Point {
    x: i32,
    y: i32
}

struct Blocked {
    dx: i32,
    dy: i32,
    by: String
}

struct DoubleBlocked {
    a: String,
    b: String
}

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
    buf.lines().map(|x| x.to_string()).collect()
}

fn get_known(data: &Vec<String>) -> HashMap<String, Point> {
    let mut map: HashMap<String, Point> = HashMap::new();
    let regex = Regex::new(r"(.*) is at (.*),(.*)").unwrap();
    for line in data {
        match regex.captures(line) {
            Some(caps) => {
                map.insert(caps[1].to_string(), Point { x: caps[2].parse().unwrap(), y: caps[3].parse().unwrap() } );
            },
            None => ()
        }
    }
    map
}

fn get_double_blocked(data: &Vec<String>) -> Vec<(String, DoubleBlocked)> {
    let mut map: Vec<(String, DoubleBlocked)> = Vec::new();
    let regex = Regex::new(r"(.*) is between (.*) and (.*)").unwrap();
    for line in data {
        match regex.captures(line) {
            Some(caps) => {
                map.push((caps[1].to_string(), DoubleBlocked { a: caps[2].to_string(), b: caps[3].to_string() } ));
            },
            None => ()
        }
    }
    map
}

fn get_blocked(data: &Vec<String>) -> Vec<(String, Blocked)> {
    let mut map: Vec<(String, Blocked)> = Vec::new();
    let regex = Regex::new(r"(.*) is (.*),(.*) from (.*)").unwrap();
    for line in data {
        match regex.captures(line) {
            Some(caps) => {
                map.push((caps[1].to_string(), Blocked { dx: caps[2].parse().unwrap(), dy: caps[3].parse().unwrap(), by: caps[4].to_string() } ));
            },
            None => ()
        }
    }
    map
}

fn find_duplicates(data: &Vec<(String, DoubleBlocked)>) -> Vec<(String, String)>{
    let mut ret: Vec<(String, String)> = Vec::new();
    for first in data.iter() {
        for second in data.iter() {
            if second.0 == first.0 {
                if first.1.a == second.1.a && first.1.b != second.1.b {
                    ret.push((first.1.b.to_string(), second.1.b.to_string()));
                } else if first.1.a == second.1.b && first.1.b != second.1.a {
                    ret.push((first.1.b.to_string(), second.1.a.to_string()));
                } else if first.1.b == second.1.a && first.1.a != second.1.b {
                    ret.push((first.1.a.to_string(), second.1.b.to_string()));
                } else if first.1.b == second.1.b && first.1.a != second.1.a {
                    ret.push((first.1.a.to_string(), second.1.a.to_string()));
                }
            }
        }
    }
    ret
}

fn calc_all_known(data: &Vec<String>) -> HashMap<String, Point> {
    let mut known = get_known(data);
    let mut blocked = get_blocked(data);
    let mut double_blocked = get_double_blocked(data);

    //deduplicate blocked
    let duplicates = find_duplicates(&double_blocked);
    for b in blocked.iter_mut() {
        for dup in duplicates.iter() {
            if b.1.by == dup.0 {
                b.1.by = dup.1.clone();
            }
        }
    }

    let mut left_to_process = 0;
    while blocked.len() + double_blocked.len() > 0 {
        left_to_process = known.len();
        let mut to_remove: Vec<String>  = Vec::new();
        for (b_id, b_data) in blocked.iter() {
            match known.get(&b_data.by) {
                Some(p) => {
                    known.insert(b_id.clone(), Point {x: p.x + b_data.dx, y: p.y + b_data.dy});
                    to_remove.push(b_id.clone());
                },
                None => {}
            };
        }
        //to_remove.iter().for_each(|x| {blocked.remove(x);});
        to_remove.clear();

        for (d_id, d_data) in double_blocked.iter() {
            if known.contains_key(&d_data.a) && known.contains_key(&d_data.b) {
                let first = known.get(&d_data.a).unwrap();
                let second = known.get(&d_data.b).unwrap();
                known.insert(d_id.clone(), Point { x: (first.x + second.x) / 2, y: (first.y + second.y) / 2});
                to_remove.push(d_id.clone());
            }
        }
        //to_remove.iter().for_each(|x| {double_blocked.remove(x);});

        if left_to_process == known.len() {
            break;
        }
    };

    known
}


fn part1(data: &Vec<String>) -> String {
    let known = calc_all_known(data);
    let shovel = known.get("SHOVEL").unwrap();
    format!("{},{}", shovel.x, shovel.y)
}

fn part2(data: &Vec<String>) -> String {
    let known = calc_all_known(data);
    let shovel = known.get("X").unwrap();
    format!("{},{}", shovel.x, shovel.y)
}

#[test]
fn test_part1() {
    assert_eq!(part1(&read_input("resources/test1.txt")), "10185,13797");
}

#[test]
fn test_part2() {
    assert_eq!(part2(&read_input("resources/test2.txt")), "0");
}
