use std::collections::HashSet;
use std::fs::File;
use std::io::Read;

fn main() {
    let mut data = read_input("resources/data.txt");
    let mut res = part1(&mut data.clone());
    println!("Part 1: {res}");
    res = part2(&mut data);
    println!("Part 2: {res}");
}

fn read_input(filename: &str) -> Vec<Vec<char>> {
    let mut f = File::open(filename).unwrap();
    let mut buf = String::new();
    f.read_to_string(&mut buf).unwrap();
    let mut ret: Vec<String> = buf.lines().map(|line| format!("#{line}#")).collect();
    let len = ret[0].len();
    ret.insert(0, "#".repeat(len));
    ret.push("#".repeat(len));
    ret.iter().map(|line| line.chars().collect()).collect()
}

fn get_possible_wires(t: &char, b: &char, l: &char, r: &char) -> HashSet<char> {
    let mut values: HashSet<char> = HashSet::from(['F', 'L', 'J', '7', '-', '|']);
    match r {
        'J' | '7' | '-' => {
            values.remove(&'J');
            values.remove(&'7');
            values.remove(&'|');
        }
        '#' | 'L' | 'F' | '|' => {
            values.remove(&'F');
            values.remove(&'L');
            values.remove(&'-');
        }
        _ => (),
    }
    match l {
        '#' | 'J' | '7' | '|' => {
            values.remove(&'J');
            values.remove(&'7');
            values.remove(&'-');
        }
        'L' | 'F' | '-' => {
            values.remove(&'F');
            values.remove(&'L');
            values.remove(&'|');
        }
        _ => (),
    }
    match b {
        '#' | 'F' | '7' | '-' => {
            values.remove(&'F');
            values.remove(&'7');
            values.remove(&'|');
        }
        'L' | 'J' | '|' => {
            values.remove(&'L');
            values.remove(&'J');
            values.remove(&'-');
        }
        _ => (),
    }
    match t {
        '#' | 'L' | 'J' | '-' => {
            values.remove(&'L');
            values.remove(&'J');
            values.remove(&'|');
        }
        'F' | '7' | '|' => {
            values.remove(&'F');
            values.remove(&'7');
            values.remove(&'-');
        }
        _ => (),
    }
    values
}

fn part1(data: &mut Vec<Vec<char>>) -> usize {
    let mut updates_made: usize = 0;
    loop {
        for row in 1..data.len() - 1 {
            for col in 1..data[row].len() - 1 {
                let top = data.get(row - 1).unwrap().get(col).unwrap();
                let bottom = data.get(row + 1).unwrap().get(col).unwrap();
                let left = data.get(row).unwrap().get(col - 1).unwrap();
                let right = data.get(row).unwrap().get(col + 1).unwrap();
                let cell_im = data.get(row).unwrap().get(col).unwrap();
                if *cell_im == '.' {
                    let vals = get_possible_wires(top, bottom, left, right);
                    if vals.len() == 1 {
                        *data.get_mut(row).unwrap().get_mut(col).unwrap() =
                            *vals.iter().next().unwrap();
                        updates_made += 1;
                    }
                }
            }
        }
        if updates_made == 0 {
            break;
        }
        updates_made = 0;
    }
    let mut score: usize = 0;
    for row in 1..data.len() - 1 {
        for col in 1..data[row].len() - 1 {
            let cell = data.get(row).unwrap().get(col).unwrap();
            score += match cell {
                '|' => 2,
                '-' => 3,
                'F' => 5,
                '7' => 7,
                'L' => 11,
                'J' => 13,
                _ => 0,
            } * (1 + (row - 1) + 1000 * (col - 1));
        }
    }
    score
}

fn part2(_data: &mut Vec<Vec<char>>) -> usize {
    0
}

#[test]
fn test_part1() {
    assert_eq!(part1(&mut read_input("resources/test1.txt")), 1853455);
}

#[test]
fn test_part2() {
    assert_eq!(part2(&mut read_input("resources/test1.txt")), 2663193);
}
