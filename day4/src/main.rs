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
    buf.lines().map(|s| s.to_string()).collect()
}

fn part1(data: &Vec<String>) -> usize {
    data.iter()
        .map(|s| min_pattern_len(s))
        .reduce(|acc, x| acc + x)
        .unwrap()
}

fn min_pattern_len(data: &String) -> usize {
    'len: for len in 1..data.len() + 1 {
        let mut pattern = vec!['?'; len];
        for (i, c) in data.chars().enumerate() {
            let current = pattern.get_mut(i % len).unwrap();
            if *current == '?' {
                *current = c;
            } else if *current != c && c != '?' {
                continue 'len;
            }
        }
        //no failures, pattern found
        return len;
    }
    panic!("impossible state")
}

fn part2(data: &Vec<String>) -> usize {
    let single_line: String = data.join("");
    min_pattern_len(&single_line)
}

#[test]
fn test_part1() {
    assert_eq!(part1(&read_input("resources/test1.txt")), 16);
}

#[test]
fn test_part2() {
    assert_eq!(part2(&read_input("resources/test2.txt")), 16);
}
