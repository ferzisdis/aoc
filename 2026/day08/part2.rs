use std::collections::{HashMap, HashSet};

fn main() {
    let input = std::fs::read_to_string("day08.txt").expect("Happy Christmas!!!");
    let mut it = input.lines();
    let seed = it.next().unwrap().trim_prefix("Seed: ");
    let start = it
        .next()
        .unwrap()
        .trim_prefix("Password start: ")
        .parse::<u64>()
        .unwrap()
        + 100000000000000;
    let len = it
        .next()
        .unwrap()
        .trim_prefix("Password length: ")
        .parse::<usize>()
        .unwrap();

    let max_capacity = 30000000;
    let mut template = Vec::<u8>::with_capacity(max_capacity);
    seed.bytes().for_each(|x| template.push(x));
    let mut real_len = template.len() as u64;

    for i in 1.. {
        if real_len > max_capacity as u64 && real_len + (i as u64) < start {
            real_len += i as u64;
            continue;
        }

        if real_len + (i as u64) < start {
            for j in (i - 1..i - 1 + i).rev() {
                template.push(template[j]);
            }

            real_len += i as u64;
            continue;
        }

        let res = template[i - 1..i - 1 + i]
            .iter()
            .rev()
            .skip((start - 1 - real_len) as usize)
            .take(len)
            .map(|x| *x as char)
            .collect::<String>();
        println!("{}", res);
        break;
    }
}
