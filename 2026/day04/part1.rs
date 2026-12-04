use std::{
    fs::File,
    io::{BufRead, BufReader},
};

fn main() {
    let res = BufReader::new(File::open("day04.txt").expect("Happy Christmas!!!"))
        .lines()
        .map(|x| x.unwrap().bytes().collect::<Vec<_>>())
        .map(|line| {
            for len in 1..=line.len() {
                let init = vec![b'?'; len];
                if line
                    .chunks(len)
                    .try_fold(init, |acc, chank| {
                        let it = acc.iter().zip(chank.iter().chain(std::iter::repeat(&b'?')));
                        if !it
                            .clone()
                            .all(|(lhs, rhs)| lhs == &b'?' || rhs == &b'?' || lhs == rhs)
                        {
                            None
                        } else {
                            Some(
                                it.map(|(lhs, rhs)| if lhs == &b'?' { *rhs } else { *lhs })
                                    .collect::<Vec<_>>(),
                            )
                        }
                    })
                    .is_none()
                {
                    continue;
                }
                return len;
            }

            unreachable!()
        })
        .sum::<usize>();

    println!("{}", res);
}
