use std::cmp::min;
use std::fs::File;
use std::io::Read;

fn main() {
    let data = read_input("resources/data.txt");
    let mut res = part1(&data);
    println!("Part 1: {res}");
    res = part2(&data);
    println!("Part 2: {res}");
}

fn read_input(filename: &str) -> Vec<Vec<char>> {
    let mut f = File::open(filename).unwrap();
    let mut buf = String::new();
    f.read_to_string(&mut buf).unwrap();
    buf.lines().map(|line| line.chars().collect()).collect()
}

fn part1(data: &Vec<Vec<char>>) -> usize {
    let mut counter: usize = 0;
    let height = data.len();
    let width = data[0].len();

    for a_row in 0..height - 1 {
        for a_col in 0..width - 1 {
            if data[a_col][a_row] == '#' {
                for b_shift in 1..min(height - a_row, width - a_col) {
                    if
                        data[a_col][a_row + b_shift] == '#'
                        && data[a_col + b_shift][a_row] == '#'
                        && data[a_col + b_shift][a_row + b_shift] == '#'
                    {
                        counter += 1;
                    }
                }
            }
        }
    }
    counter
}

fn part2(data: &Vec<Vec<char>>) -> usize {
    let mut counter: usize = 0;
    let height = data.len();
    let width = data[0].len();

    for a_row in 0..height - 1 {
        for a_col in 0..width - 1 {
            //Check points in 3-6 hrs sector
            if data[a_row][a_col] == '#' {
                for row_shift in 0..height - a_row {
                    for col_shift in 1..width - a_col {
                        if is_square(a_row, a_col,row_shift, col_shift, data) {
                            counter += 1
                        }
                    }
                }
            }
        }
    }
    counter
}

fn is_square(start_row: usize, start_col: usize, row_shift: usize, col_shift: usize, data: &Vec<Vec<char>>) -> bool {
    let height = data.len() as isize;
    let width = data[0].len() as isize;
    let p2_row = start_row as isize + row_shift as isize;
    let p2_col = start_col as isize + col_shift as isize;

    let p3_row = p2_row + col_shift as isize;
    let p3_col = p2_col - row_shift as isize;

    let p4_row = p3_row - row_shift as isize;
    let p4_col = p3_col - col_shift as isize;

    if p3_col < 0 || p3_col >= height || p3_row < 0 || p3_row >= width {
        return false;
    }
    if p4_col < 0 || p4_col >= height || p4_row < 0 || p4_row >= width {
        return false;
    }

    data[p2_row as usize][p2_col as usize] == '#'
        && data[p3_row as usize][p3_col as usize] == '#'
        && data[p4_row as usize][p4_col as usize] == '#'
}

#[test]
fn test_part1() {
    assert_eq!(part1(&read_input("resources/test1.txt")), 5);
}

#[test]
fn test_part2() {
    assert_eq!(part2(&read_input("resources/test2.txt")), 6);
}
