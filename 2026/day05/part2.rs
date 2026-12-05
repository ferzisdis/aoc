use std::{
    collections::HashSet,
    fs::File,
    io::{BufRead, BufReader, Read},
};

fn main() {
    let input = std::fs::read_to_string("day05.txt").expect("Happy Christmas!!!");
    let parts = input.split_whitespace().collect::<Vec<_>>();

    let mut hs = HashSet::new();
    solve(0, &parts, &mut hs);
    println!("{}", hs.into_iter().sum::<u64>());
}

fn solve(acc: u64, ops: &Vec<&str>, hs: &mut HashSet<u64>) {
    for op in ops {
        let res = calc(acc, op);
        if hs.insert(res) {
            solve(res, ops, hs);
        }
    }
}

fn calc(acc: u64, s: &str) -> u64 {
    let res = match s.trim_prefix('[').trim_suffix(']') {
        x if x.starts_with('*') => acc * x.trim_prefix('*').parse::<u64>().unwrap(),
        x if x.starts_with('/') => acc / x.trim_prefix('/').parse::<u64>().unwrap(),
        "oct" => format!("{:o}", acc).parse::<u64>().unwrap(),
        "bksp" => acc / 10,
        x if x.contains("->") => {
            let (from, to) = x.split_once("->").unwrap();
            format!("{}", acc).replace(from, to).parse::<u64>().unwrap()
        }
        x => acc * 10 + x.parse::<u64>().unwrap(),
    };
    if res >= 10000 {
        acc
    } else {
        res
    }
}
