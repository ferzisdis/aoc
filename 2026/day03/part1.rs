use std::{
    collections::HashMap,
    fs::File,
    io::{BufRead, BufReader, Read},
};

fn main() {
    let area = BufReader::new(File::open("day03.txt").expect("Happy Christmas!!!"))
        .lines()
        .map(|x| x.unwrap().bytes().collect::<Vec<_>>())
        .collect::<Vec<_>>();

    let mut res = 0;
    for cidx in 0..area[0].len() {
        for ridx in 0..area.len() {
            for len in 1..=(area[0].len() - (cidx + 1)) {
                if [
                    area.get(ridx).and_then(|raw| raw.get(cidx)),
                    area.get(ridx).and_then(|raw| raw.get(cidx + len)),
                    area.get(ridx + len).and_then(|raw| raw.get(cidx + len)),
                    area.get(ridx + len).and_then(|raw| raw.get(cidx)),
                ]
                .iter()
                .all(|x| x.is_some_and(|x| *x == b'#'))
                {
                    res += 1
                }
            }
        }
    }

    println!("{}", res);
}
