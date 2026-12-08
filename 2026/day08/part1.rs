use std::collections::{HashMap, HashSet};

fn main() {
    let input = std::fs::read_to_string("day08.txt").expect("Happy Christmas!!!");
    let mut it = input.lines();
    let seed = it.next().unwrap().trim_prefix("Seed: ");
    let start = it
        .next()
        .unwrap()
        .trim_prefix("Password start: ")
        .parse::<usize>()
        .unwrap();
    let len = it
        .next()
        .unwrap()
        .trim_prefix("Password length: ")
        .parse::<usize>()
        .unwrap();

    let mut template = String::new();
    template.push_str(seed);
    for i in 1.. {
        if template.len() > start + len {
            break;
        }

        let part = template[i - 1..i - 1 + i].chars().rev().collect::<String>();
        template.push_str(&part);
    }

    println!("{}", &template[start - 1..start - 1 + len])
}
