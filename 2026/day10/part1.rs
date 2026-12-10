use std::collections::{HashSet, VecDeque};

fn main() {
    let input = std::fs::read_to_string("day10.txt").expect("Happy Christmas!!!");
    let mut it = input.lines();

    let mut boards = Vec::new();
    let mut tmp_board = Vec::new();
    while let Some(line) = it.next() {
        if line.len() == 0 {
            boards.push(tmp_board);
            tmp_board = Vec::new();

            _ = it.next();
        }

        tmp_board.push(line.chars().map(|ch| ch as u8).collect::<Vec<_>>());
    }
    boards.push(tmp_board);

    let mut res = 0;
    for board in boards {
        let solved = solve(&board);
        println!("solved {}", solved);
        res = if res == 0 { solved } else { res * solved }
    }
    println!("res {}", res);
}

fn solve(board: &Vec<Vec<u8>>) -> usize {
    let starts = board
        .iter()
        .enumerate()
        .flat_map(|(i, line)| line.iter().enumerate().map(move |(j, v)| (i, j, v)))
        .filter(|(_, _, v)| **v == b'@')
        .map(|(i, j, _)| (i, j))
        .collect::<Vec<_>>();
    let destinations = board
        .iter()
        .enumerate()
        .flat_map(|(i, line)| line.iter().enumerate().map(move |(j, v)| (i, j, v)))
        .filter(|(_, _, v)| **v == b'S')
        .map(|(i, j, _)| (i, j))
        .collect::<HashSet<_>>();

    let mut res = 0;

    for start in starts {
        let mut q = VecDeque::new();
        let mut visited = HashSet::new();

        q.push_back((start, 0));

        while let Some(((i, j), len)) = q.pop_front() {
            if destinations.contains(&(i, j)) {
                res += len;
                break;
            }

            if !visited.insert((i, j)) {
                continue;
            }

            for (di, dj) in [
                (i.wrapping_sub(1), j),
                (i, j.wrapping_add(1)),
                (i.wrapping_add(1), j),
                (i, j.wrapping_sub(1)),
            ] {
                if matches!(
                    board.get(di).and_then(|line| line.get(dj)),
                    Some(b'.') | Some(b'S')
                ) {
                    q.push_back(((di, dj), len + 1));
                }
            }
        }
    }
    res
}
