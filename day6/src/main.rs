extern crate core;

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

fn read_input(filename: &str) -> Vec<String> {
    let mut f = File::open(filename).unwrap();
    let mut buf = String::new();
    f.read_to_string(&mut buf).unwrap();
    buf.lines().map(|x| x.to_string()).collect()
}

fn get_nodes(data: &Vec<String>) -> HashMap<u32, HashSet<u32>> {
    let mut nodes: HashMap<u32, HashSet<u32>> = HashMap::new();
    for line in data {
        let parts: Vec<&str> = line.split("-").collect();
        let node_value: u32 = parts[0].parse().unwrap();
        let connections: Vec<u32> = parts[1].split(",").map(|x| x.parse().unwrap()).collect();
        let connections_set: HashSet<u32> = connections.iter().map(|x| *x).collect();
        if !nodes.contains_key(&node_value) {
            nodes.insert(node_value, connections_set);
        } else {
            for i in connections.iter() {
                nodes.get_mut(&node_value).unwrap().insert(*i);
            }
        }
        for c in connections {
            if nodes.contains_key(&c) {
                nodes.get_mut(&c).unwrap().insert(node_value);
            } else {
                let mut con: HashSet<u32> = HashSet::new();
                con.insert(node_value);
                nodes.insert(c, con);
            }
        }
    }
    nodes
}

fn part1(data: &Vec<String>) -> usize {
    let nodes = get_nodes(data);
    let corners: Vec<u32> = nodes
        .iter()
        .filter(|x| ((*x).1).len() == 2)
        .map(|x| *x.0)
        .collect();
    let steps_to_center = nodes.len().isqrt() - 1;
    let mut distances: HashMap<u32, usize> = HashMap::new();
    for corner in corners {
        calc_distances(&nodes, corner, 0, &mut distances, steps_to_center);
    }
    let center: Vec<u32> = distances
        .iter()
        .filter(|x| *(x.1) == steps_to_center)
        .map(|x| *x.0)
        .collect();

    center[0] as usize
}

fn calc_distances(
    nodes: &HashMap<u32, HashSet<u32>>,
    start: u32,
    steps: usize,
    distances: &mut HashMap<u32, usize>,
    limit: usize,
) {
    if steps > limit {
        return;
    }
    if distances.contains_key(&start) {
        if *distances.get(&start).unwrap() <= steps {
            return;
        }
    }
    distances.insert(start, steps);
    for connected_val in nodes.get(&start).unwrap() {
        calc_distances(nodes, *connected_val, steps + 1, distances, limit);
    }
}

fn part2(_data: &Vec<String>) -> usize {
    0
}

#[test]
fn test_part1() {
    assert_eq!(part1(&read_input("resources/test1.txt")), 6);
}

#[test]
fn test_part2() {
    assert_eq!(part2(&read_input("resources/test2.txt")), 0);
}
