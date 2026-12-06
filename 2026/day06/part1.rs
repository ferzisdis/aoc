use std::{
    collections::{HashMap, HashSet},
    fs::File,
    io::{BufRead, BufReader, Read},
};

fn main() {
    let graph = std::fs::read_to_string("day06.txt")
        .expect("Happy Christmas!!!")
        .lines()
        .fold(HashMap::new(), |mut acc, line| {
            let (from, rhs) = line.split_once("-").unwrap();
            for to in rhs.split(",") {
                acc.entry(from.parse::<u64>().unwrap())
                    .or_insert(HashSet::new())
                    .insert(to.parse::<u64>().unwrap());
                acc.entry(to.parse::<u64>().unwrap())
                    .or_insert(HashSet::new())
                    .insert(from.parse::<u64>().unwrap());
            }
            acc
        });

    let mut queue = graph
        .iter()
        .filter(|(_, v)| v.len() == 2)
        .map(|(key, _)| key)
        .collect::<HashSet<_>>();
    let mut visited = HashSet::new();

    loop {
        println!("{:?}", queue);
        if queue.len() <= 1 {
            break;
        }
        let mut next_queue = HashSet::new();
        for v in queue {
            if !visited.insert(v) {
                continue;
            }

            for nv in &graph[v] {
                if visited.contains(nv) {
                    continue;
                }
                next_queue.insert(nv);
            }
        }
        queue = next_queue;
    }

    println!("{}", queue.iter().next().unwrap())
}
