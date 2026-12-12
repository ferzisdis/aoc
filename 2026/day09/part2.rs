use std::{
    collections::{HashMap, HashSet, VecDeque},
    iter::Map,
    thread,
};

fn main() {
    let handle = thread::Builder::new()
        .stack_size(512 * 1024 * 1024)
        .spawn(|| {
            solve();
        })
        .unwrap();

    handle.join().unwrap();
}

fn solve() {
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
        let options = get_candidates(&board, i, j);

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

    let total = board
        .iter()
        .enumerate()
        .flat_map(|(i, line)| line.iter().enumerate().map(move |(j, val)| (i, j, val)))
        .filter(|(_, _, val)| **val != b'#')
        .count();

    let start = board
        .iter()
        .enumerate()
        .flat_map(|(i, line)| line.iter().enumerate().map(move |(j, val)| (i, j, val)))
        .filter(|(_, _, val)| **val == b'F')
        .map(|(i, j, _)| (i, j))
        .next()
        .unwrap();

    let pathes = print_regions_count(&mut board);

    for line in board.iter() {
        println!("{}", line.iter().map(|x| *x as char).collect::<String>())
    }

    if !dfs(
        start,
        (start.0 + 1, start.1),
        start,
        0,
        total,
        &mut board,
        &pathes,
    ) {
        println!("Not found!")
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

fn print_regions_count(
    board: &mut Vec<Vec<u8>>,
) -> (
    HashMap<(usize, usize), (usize, Vec<(usize, usize, u8)>)>,
    Vec<Vec<Vec<(usize, usize, u8)>>>,
) {
    let mut starts = board
        .iter()
        .enumerate()
        .flat_map(|(i, line)| line.iter().enumerate().map(move |(j, val)| (i, j, val)))
        .filter(|(_, _, val)| **val == b'.')
        .map(|(i, j, _)| (i, j))
        .collect::<HashSet<_>>();

    println!("starts {}", starts.len());

    let mut res = 1;
    let mut regions = Vec::new();
    while starts.len() > 0 {
        let start = starts.iter().next().unwrap().clone();

        let mut region = HashSet::new();
        let mut st = Vec::new();
        st.push(start);

        while let Some(s) = st.pop() {
            if !starts.contains(&s) {
                continue;
            }
            starts.remove(&s);

            for n in nearest(s.0, s.1) {
                st.push(n);
            }
            region.insert(s);
        }
        regions.push(region);
    }

    let mut patch_gropus = Vec::new();
    let mut patch_index = HashMap::new();
    for mut region in regions {
        println!("region with {}", region.len());
        let mut perms = HashSet::new();
        dfs_region(&mut region, board, &mut perms);
        println!("permutations {}", perms.len());

        let mut patches = Vec::new();
        for perm in perms {
            let nocycled = region.iter().all(|point| {
                let (l, r) = match perm[point.0][point.1] {
                    b'|' => ((point.0 - 1, point.1), (point.0 + 1, point.1)),
                    b'-' => ((point.0, point.1 - 1), (point.0, point.1 + 1)),
                    b'F' => ((point.0 + 1, point.1), (point.0, point.1 + 1)),
                    b'7' => ((point.0 + 1, point.1), (point.0, point.1 - 1)),
                    b'L' => ((point.0 - 1, point.1), (point.0, point.1 + 1)),
                    b'J' => ((point.0 - 1, point.1), (point.0, point.1 - 1)),
                    _ => unreachable!(),
                };

                !check_cycle(*point, l, *point, 0, &perm)
                    && !check_cycle(*point, r, *point, 0, &perm)
            });

            if !nocycled {
                println!("cycle found!");

                continue;
            }

            let mut patch = Vec::new();
            for point in &region {
                patch.push((point.0, point.1, perm[point.0][point.1]));
            }
            patches.push(patch);
        }

        let mut patch_cleanup = Vec::new();
        for point in &region {
            patch_cleanup.push((point.0, point.1, b'.'));
        }

        for point in &region {
            patch_index.insert(point.clone(), (patch_gropus.len(), patch_cleanup.clone()));
        }

        assert!(patches.len() != 0);
        res = res * patches.len();
        println!("total regions: {}", res);
        patch_gropus.push(patches);
    }

    println!("total regions: {}", res);
    (patch_index, patch_gropus)
}

fn check_cycle(
    start: (usize, usize),
    prev: (usize, usize),
    current: (usize, usize),
    len: usize,
    board: &Vec<Vec<u8>>,
) -> bool {
    if start == current && len != 0 {
        return true;
    }

    if matches!(
        board.get(current.0).and_then(|line| line.get(current.1)),
        Some(b'.')
    ) {
        return false;
    }

    let next = next_on_board(prev, current, board);
    return check_cycle(start, current, next, len + 1, board);
}

fn dfs_region(
    region: &mut HashSet<(usize, usize)>,
    board: &mut Vec<Vec<u8>>,
    results: &mut HashSet<Vec<Vec<u8>>>,
) -> bool {
    if region.len() == 0 {
        results.insert(board.clone());
        return true;
    }
    let cur = region.iter().next().unwrap().clone();
    region.remove(&cur);
    for candidate in get_candidates(board, cur.0, cur.1) {
        board[cur.0][cur.1] = candidate;
        if dfs_region(region, board, results) {
            // return true;
        }
        board[cur.0][cur.1] = b'.';
    }
    region.insert(cur);

    false
}

fn dfs(
    start: (usize, usize),
    prev: (usize, usize),
    current: (usize, usize),
    len: usize,
    total: usize,
    board: &mut Vec<Vec<u8>>,
    patches: &(
        HashMap<(usize, usize), (usize, Vec<(usize, usize, u8)>)>,
        Vec<Vec<Vec<(usize, usize, u8)>>>,
    ),
) -> bool {
    if len > total {
        return false;
    }
    if start == current && len == total {
        return true;
    }

    // println!("len = {}, total = {}", len, total);

    let next = next_on_board(prev, current, board);

    // println!("Next is {:?}", next);

    if matches!(
        board.get(next.0).and_then(|line| line.get(next.1)),
        Some(b'#') | None
    ) {
        println!("Next is unreacheble {:?}", next);
        return false;
    }

    if !matches!(
        board.get(next.0).and_then(|line| line.get(next.1)),
        Some(b'.')
    ) {
        return dfs(start, current, next, len + 1, total, board, patches);
    }

    let (group_index, cleanup) = &patches.0[&next];
    for patch in &patches.1[*group_index] {
        for (i, j, v) in patch {
            board[*i][*j] = *v;
        }
        if len < 150 {
            println!("{:?} of {}", next, patches.1[*group_index].len())
        }
        if dfs(start, current, next, len + 1, total, board, patches) {
            return true;
        }
    }

    for (i, j, v) in cleanup {
        board[*i][*j] = *v;
    }

    false
}

fn next_on_board(
    prev: (usize, usize),
    current: (usize, usize),
    board: &Vec<Vec<u8>>,
) -> (usize, usize) {
    let next = match (
        board[current.0][current.1],
        current.0 as i32 - prev.0 as i32,
        current.1 as i32 - prev.1 as i32,
    ) {
        // bottom -> up
        (b'F', -1, 0) => (current.0, current.1.wrapping_add(1)),
        (b'|', -1, 0) => (current.0.wrapping_sub(1), current.1),
        (b'7', -1, 0) => (current.0, current.1.wrapping_sub(1)),

        // right -> left
        (b'F', 0, -1) => (current.0.wrapping_add(1), current.1),
        (b'-', 0, -1) => (current.0, current.1.wrapping_sub(1)),
        (b'L', 0, -1) => (current.0.wrapping_sub(1), current.1),

        // up -> bottom
        (b'|', 1, 0) => (current.0.wrapping_add(1), current.1),
        (b'L', 1, 0) => (current.0, current.1.wrapping_add(1)),
        (b'J', 1, 0) => (current.0, current.1.wrapping_sub(1)),

        // left -> right
        (b'-', 0, 1) => (current.0, current.1.wrapping_add(1)),
        (b'J', 0, 1) => (current.0.wrapping_sub(1), current.1),
        (b'7', 0, 1) => (current.0.wrapping_add(1), current.1),

        x => unreachable!("x= ({},{},{})", x.0 as char, x.1, x.2),
    };
    next
}

fn get_candidates(board: &Vec<Vec<u8>>, i: usize, j: usize) -> Vec<u8> {
    if !matches!(board.get(i).and_then(|line| line.get(j)), Some(b'.')) {
        return Vec::new();
    }
    let mut options = HashSet::from([b'-', b'|', b'F', b'7', b'J', b'L']);
    match board.get(i.wrapping_sub(1)).and_then(|v| v.get(j)) {
        None | Some(b'#') | Some(b'-') | Some(b'J') | Some(b'L') => [b'|', b'J', b'L'].as_slice(),
        Some(b'|') | Some(b'F') | Some(b'7') => &[b'-', b'7', b'F'].as_slice(),
        Some(b'.') => [].as_slice(),
        _ => unreachable!("TOP"),
    }
    .iter()
    .for_each(|b| {
        options.remove(b);
    });
    match board.get(i).and_then(|v| v.get(j.wrapping_add(1))) {
        None | Some(b'#') | Some(b'|') | Some(b'F') | Some(b'L') => [b'-', b'F', b'L'].as_slice(),
        Some(b'-') | Some(b'J') | Some(b'7') => &[b'|', b'7', b'J'].as_slice(),
        Some(b'.') => [].as_slice(),
        _ => unreachable!("RIGHT"),
    }
    .iter()
    .for_each(|b| {
        options.remove(b);
    });
    match board.get(i.wrapping_add(1)).and_then(|v| v.get(j)) {
        None | Some(b'#') | Some(b'-') | Some(b'F') | Some(b'7') => [b'|', b'F', b'7'].as_slice(),
        Some(b'|') | Some(b'J') | Some(b'L') => &[b'-', b'J', b'L'].as_slice(),
        Some(b'.') => [].as_slice(),
        _ => unreachable!("BOTTOM"),
    }
    .iter()
    .for_each(|b| {
        options.remove(b);
    });
    match board.get(i).and_then(|v| v.get(j.wrapping_sub(1))) {
        None | Some(b'#') | Some(b'|') | Some(b'J') | Some(b'7') => [b'-', b'J', b'7'].as_slice(),
        Some(b'-') | Some(b'F') | Some(b'L') => &[b'|', b'F', b'L'].as_slice(),
        Some(b'.') => [].as_slice(),
        _ => unreachable!("LEFT"),
    }
    .iter()
    .for_each(|b| {
        options.remove(b);
    });
    options.into_iter().collect::<Vec<_>>()
}

fn nearest(i: usize, j: usize) -> [(usize, usize); 4] {
    [
        (i.wrapping_sub(1), j),
        (i, j.wrapping_add(1)),
        (i.wrapping_add(1), j),
        (i, j.wrapping_sub(1)),
    ]
}
