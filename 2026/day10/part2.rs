use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap, HashSet, VecDeque},
    ops::Mul,
};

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
    for board in boards.iter() {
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
    let mut cache = HashMap::new();

    {
        let mut pq = BinaryHeap::new();
        // let mut q = VecDeque::new();
        let mut visited = HashSet::new();

        pq.push(Reverse((
            starts
                .iter()
                .map(|s| to_finish(*s, board, &mut cache))
                .max()
                .unwrap(),
            0,
            starts,
        )));

        while let Some(Reverse((weight, len, robots))) = pq.pop() {
            // println!("len = {}", len);
            if robots.iter().all(|pos| destinations.contains(pos)) {
                res += len;
                break;
            }

            if visited.contains(&robots) {
                continue;
            }
            //
            //             println!(
            //                 "cache {}, q {}, len {}, w {}",
            //                 visited.len(),
            //                 pq.len(),
            //                 len,
            //                 weight
            //             );

            for (di, dj) in [(-1, 0), (0, 1), (1, 0), (0, -1)] {
                let mut robots_new = Vec::new();
                for (i, j) in &robots {
                    if matches!(
                        board
                            .get(i.wrapping_add_signed(di))
                            .and_then(|line| line.get(j.wrapping_add_signed(dj))),
                        Some(b'.') | Some(b'S') | Some(b'@')
                    ) {
                        robots_new.push((i.wrapping_add_signed(di), j.wrapping_add_signed(dj)));
                    } else {
                        robots_new.push((*i, *j));
                    }
                }
                pq.push(Reverse((
                    len + 1
                        + robots_new
                            .iter()
                            .map(|s| to_finish(*s, board, &mut cache))
                            .max()
                            .unwrap(),
                    len + 1,
                    robots_new,
                )));
            }

            visited.insert(robots);
        }
    }
    res
}

fn to_finish(
    start: (usize, usize),
    board: &Vec<Vec<u8>>,
    cache: &mut HashMap<(usize, usize), usize>,
) -> usize {
    if cache.contains_key(&start) {
        return cache[&start];
    }
    let mut q = VecDeque::new();
    let mut visited = HashSet::new();

    q.push_back((start, 0));

    while let Some(((i, j), len)) = q.pop_front() {
        if matches!(board.get(i).and_then(|line| line.get(j)), Some(b'S')) {
            cache.insert(start, len);
            return len;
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
                Some(b'.') | Some(b'S') | Some(b'@')
            ) {
                q.push_back(((di, dj), len + 1));
            }
        }
    }

    unreachable!()
}
