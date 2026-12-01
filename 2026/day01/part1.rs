use std::{
    collections::HashMap,
    fs::File,
    io::{BufRead, BufReader},
};

fn main() {
    let mut pairs = BufReader::new(File::open("day01.txt").expect("Happy Christmas!!!"))
        .lines()
        .map(|x| x.unwrap().parse::<u32>().unwrap())
        .fold(HashMap::new(), |mut acc, x| {
            *acc.entry(x).or_insert(0) += 1;
            acc
        })
        .into_iter()
        .collect::<Vec<_>>();

    pairs.sort_by_key(|(_, cnt)| *cnt);
    pairs.reverse();
    let res = pairs
        .into_iter()
        .map(|(id, _)| id as u64)
        .take(3)
        .product::<u64>();

    println!("{}", res);
}
