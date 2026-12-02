use std::{
    collections::HashMap,
    fs::File,
    io::{BufRead, BufReader, Read},
};

fn main() {
    let pattern = "roygbv";
    let mut program = BufReader::new(File::open("day02.txt").expect("Happy Christmas!!!"))
        .bytes()
        .map(|x| x.unwrap())
        .collect::<Vec<_>>();
    program.sort_by_key(|x| {
        let pos = pattern.bytes().position(|ch| ch == *x).unwrap();

        if pos == 0 {
            0
        } else {
            pattern.len() - pos
        }
    });

    println!(
        "{:?}",
        program.iter().map(|x| *x as char).collect::<String>()
    );

    let res = program
        .into_iter()
        .fold((0, b'r'), |(total, prev), next| {
            let l = pattern.bytes().position(|ch| ch == prev).unwrap();
            let r = pattern.bytes().position(|ch| ch == next).unwrap();
            let steps = if r <= l { r + pattern.len() - l } else { r - l };
            (total + steps, next)
        })
        .0;

    println!("{}", res);
}
