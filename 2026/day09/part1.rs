use std::collections::{HashMap, HashSet, VecDeque};

fn main() {
    let mut board = std::fs::read_to_string("day09.txt")
        .expect("Happy Christmas!!!")
        .lines()
        .map(|x| x.chars().map(|ch| ch as u8).collect::<Vec<_>>())
        .collect::<Vec<_>>();

    let mut q = VecDeque::new();
    board
        .iter()
        .enumerate()
        .flat_map(|(i, line)| line.iter().enumerate().map(move |(j, val)| (i, j, val)))
        .for_each(|(i, j, val)| {
            if *val == b'.' {
                q.push_back((i, j));
            }
        });

    while q.len() > 0 {
        let (i, j) = q.pop_front().unwrap();
        if !matches!(board.get(i).and_then(|line| line.get(j)), Some(b'.')) {
            continue;
        }
        let mut options = HashSet::from([b'-', b'|', b'F', b'7', b'J', b'L']);
        match board.get(i.wrapping_sub(1)).and_then(|v| v.get(j)) {
            None | Some(b'#') | Some(b'-') | Some(b'J') | Some(b'L') => {
                [b'|', b'J', b'L'].as_slice()
            }
            Some(b'|') | Some(b'F') | Some(b'7') => &[b'-', b'7', b'F'].as_slice(),
            Some(b'.') => [].as_slice(),
            _ => unreachable!("TOP"),
        }
        .iter()
        .for_each(|b| {
            options.remove(b);
        });

        match board.get(i).and_then(|v| v.get(j.wrapping_add(1))) {
            None | Some(b'#') | Some(b'|') | Some(b'F') | Some(b'L') => {
                [b'-', b'F', b'L'].as_slice()
            }
            Some(b'-') | Some(b'J') | Some(b'7') => &[b'|', b'7', b'J'].as_slice(),
            Some(b'.') => [].as_slice(),
            _ => unreachable!("RIGHT"),
        }
        .iter()
        .for_each(|b| {
            options.remove(b);
        });

        match board.get(i.wrapping_add(1)).and_then(|v| v.get(j)) {
            None | Some(b'#') | Some(b'-') | Some(b'F') | Some(b'7') => {
                [b'|', b'F', b'7'].as_slice()
            }
            Some(b'|') | Some(b'J') | Some(b'L') => &[b'-', b'J', b'L'].as_slice(),
            Some(b'.') => [].as_slice(),
            _ => unreachable!("BOTTOM"),
        }
        .iter()
        .for_each(|b| {
            options.remove(b);
        });

        match board.get(i).and_then(|v| v.get(j.wrapping_sub(1))) {
            None | Some(b'#') | Some(b'|') | Some(b'J') | Some(b'7') => {
                [b'-', b'J', b'7'].as_slice()
            }
            Some(b'-') | Some(b'F') | Some(b'L') => &[b'|', b'F', b'L'].as_slice(),
            Some(b'.') => [].as_slice(),
            _ => unreachable!("LEFT"),
        }
        .iter()
        .for_each(|b| {
            options.remove(b);
        });

        if options.len() == 1 {
            let decided = options.iter().next().unwrap();
            board[i][j] = *decided;

            for (di, dj) in [
                (i.wrapping_sub(1), j),
                (i, j.wrapping_add(1)),
                (i.wrapping_add(1), j),
                (i, j.wrapping_sub(1)),
            ] {
                if matches!(board.get(di).and_then(|line| line.get(dj)), Some(b'.')) {
                    q.push_back((di, dj));
                }
            }
        }
    }

    for line in board.iter() {
        println!("{}", line.iter().map(|x| *x as char).collect::<String>())
    }

    let res = board
        .iter()
        .enumerate()
        .flat_map(|(i, line)| line.iter().enumerate().map(move |(j, val)| (i, j, val)))
        .map(|(i, j, v)| match v {
            b'|' => 2,
            b'-' => 3,
            b'F' => 5,
            b'7' => 7,
            b'L' => 11,
            b'J' => 13,
            _ => 0
        } * (1 + i + j * 1000))
        .sum::<usize>();
    println!("res {}", res);
}
