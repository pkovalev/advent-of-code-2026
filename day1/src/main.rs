use std::collections::HashMap;
use std::fs::File;
use std::io::Read;

fn main() {
    let data = read_input("resources/data.txt");
    let mut res = part1(&data);
    println!("Part 1: {res}");
    res = part2(&data);
    println!("Part 2: {res}");
}

fn read_input(filename: &str) -> Vec<usize> {
    let mut f = File::open(filename).unwrap();
    let mut buf = String::new();
    f.read_to_string(&mut buf).unwrap();
    buf.lines().map(|line| line.parse().unwrap()).collect()
}
fn part1(data: &Vec<usize>) -> usize {
    let map = get_weight(data);
    let mut values: Vec<_> = map.iter().collect();
    values.sort_by(|a, b| a.1.cmp(b.1).reverse());
    values.get(0).unwrap().0 * values.get(1).unwrap().0 * values.get(2).unwrap().0
}
fn part2(data: &Vec<usize>) -> usize {
    let map = get_weight(data);
    let mut values: Vec<_> = map.iter().collect();
    values.sort_by(|a, b| a.1.cmp(b.1));
    values.get(0).unwrap().0 * values.get(1).unwrap().0 * values.get(2).unwrap().0
}

fn get_weight(data: &Vec<usize>) -> HashMap<usize, usize> {
    let mut map: HashMap<usize, usize> = HashMap::new();
    data.iter().for_each(|item| {
        match map.get_mut(item) {
            Some(x) => *x += 1,
            None => {map.insert(*item, 1);},
        };
    });
    map
}

#[test]
fn test_part1() {
    assert_eq!(part1(&read_input("resources/test.txt")), 186276);
}

#[test]
fn test_part2() {
    assert_eq!(part2(&read_input("resources/test.txt")), 193050);
}
