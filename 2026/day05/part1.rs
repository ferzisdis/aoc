use std::{
    collections::HashSet,
    fs::File,
    io::{BufRead, BufReader, Read},
};

fn main() {
    let input = std::fs::read_to_string("test.txt").expect("Happy Christmas!!!");
    let parts = input.split_whitespace().collect::<Vec<_>>();

    let mut hs = HashSet::new();

    for i in 0..parts.len() {
        for j in 0..parts.len() {
            for k in 0..parts.len() {
                let res = calc(vec![parts[i], parts[j], parts[k]]);
                if !hs.insert(res) {
                    println!("{}: {} {} {}", res, parts[i], parts[j], parts[k])
                }
            }
        }
    }

    println!("{}", hs.into_iter().sum::<u64>());
}

fn calc(ops: Vec<&str>) -> u64 {
    ops.into_iter()
        .fold(0u64, |acc, s| match s.trim_prefix('[').trim_suffix(']') {
            x if x.starts_with('*') => acc * x.trim_prefix('*').parse::<u64>().unwrap(),
            x if x.starts_with('/') => acc / x.trim_prefix('/').parse::<u64>().unwrap(),
            "oct" => format!("{:o}", acc).parse::<u64>().unwrap(),
            "bksp" => acc / 10,
            x if x.contains("->") => {
                let (from, to) = x.split_once("->").unwrap();
                format!("{}", acc).replace(from, to).parse::<u64>().unwrap()
            }
            x => acc * 10 + x.parse::<u64>().unwrap(),
        })
}
