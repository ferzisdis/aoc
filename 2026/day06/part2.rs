use std::{
    collections::{HashMap, HashSet},
    fs::File,
    io::{BufRead, BufReader, Read},
};

fn main() {
    let graph = std::fs::read_to_string("day06.txt")
        .expect("Happy Christmas!!!")
        .lines()
        .fold(HashMap::new(), |mut acc, line| {
            let (from, rhs) = line.split_once("-").unwrap();
            for to in rhs.split(",") {
                acc.entry(from.parse::<u64>().unwrap())
                    .or_insert(HashSet::new())
                    .insert(to.parse::<u64>().unwrap());
                acc.entry(to.parse::<u64>().unwrap())
                    .or_insert(HashSet::new())
                    .insert(from.parse::<u64>().unwrap());
            }
            acc
        });

    let mut distances: HashMap<u64, Vec<usize>> = HashMap::new();
    for v in &graph {
        distances.entry(*v.0).or_insert(Vec::new());
    }

    let mut initial = vec![(1u64, (47, 30)), (2u64, (29, 59)), (3u64, (56, 35))];

    for id in &initial {
        fill_distance(id.0, &mut distances, &graph);
    }

    loop {
        let mut uniques = HashMap::new();
        for (id, dist) in &distances {
            uniques.entry(dist.clone()).or_insert(Vec::new()).push(id);
        }

        println!(
            "{} of {}",
            uniques.iter().filter(|(_, v)| v.len() == 1).count(),
            uniques.len()
        );

        println!("2026 has a conflicts: {}", uniques[&distances[&2026]].len());
        if uniques[&distances[&2026]].len() == 1 {
            break;
        }

        let pushed = uniques
            .iter()
            .filter(|(_, v)| {
                v.len() == 1 && !initial.iter().any(|x| x.0 == **v.iter().next().unwrap())
            })
            .map(|(_, v)| {
                let id = **v.iter().next().unwrap();
                let coords = triangulate(&initial, id, &graph);
                (id, coords)
            })
            .filter(|(_, coords)| coords.len() == 1)
            .map(|(id, coords)| (id, coords.into_iter().next().unwrap()))
            .next()
            .unwrap();

        println!("add new: {:?}", pushed);

        initial.push(pushed);
        fill_distance(pushed.0, &mut distances, &graph);
    }

    let res = triangulate(&initial, 2026, &graph);
    println!("{:?}", res);
}

fn triangulate(
    initial: &Vec<(u64, (i32, i32))>,
    target: u64,
    graph: &HashMap<u64, HashSet<u64>>,
) -> HashSet<(i32, i32)> {
    let mut it = initial.into_iter();
    let (id, coord) = it.next().unwrap();
    let mut res = get_coords_by_distance(*coord, get_distance(*id, target, &graph));
    for (id, coord) in it {
        res = res
            .intersection(&get_coords_by_distance(
                *coord,
                get_distance(*id, target, &graph),
            ))
            .map(|x| *x)
            .collect::<HashSet<_>>()
    }
    res
}

fn fill_distance(
    from: u64,
    res: &mut HashMap<u64, Vec<usize>>,
    graph: &HashMap<u64, HashSet<u64>>,
) {
    let mut queue = HashSet::new();
    queue.insert(from);
    let mut visited = HashSet::new();

    for dist in 1.. {
        if queue.len() == 0 {
            return;
        }
        let mut next_queue = HashSet::new();
        for v in queue {
            if !visited.insert(v) {
                continue;
            }

            for nv in &graph[&v] {
                if visited.contains(nv) {
                    continue;
                }
                res.entry(v).and_modify(|x| x.push(dist));
                next_queue.insert(*nv);
            }
        }
        queue = next_queue;
    }
}

fn get_distance(from: u64, to: u64, graph: &HashMap<u64, HashSet<u64>>) -> usize {
    let mut queue = HashSet::new();
    queue.insert(from);
    let mut visited = HashSet::new();

    for dist in 1.. {
        let mut next_queue = HashSet::new();
        for v in queue {
            if !visited.insert(v) {
                continue;
            }

            for nv in &graph[&v] {
                if *nv == to {
                    return dist;
                }
                if visited.contains(nv) {
                    continue;
                }
                next_queue.insert(*nv);
            }
        }
        queue = next_queue;
    }

    unreachable!()
}

fn get_coords_by_distance(init: (i32, i32), dist: usize) -> HashSet<(i32, i32)> {
    let mut queue = HashSet::new();
    queue.insert(init);
    let mut visited = HashSet::new();

    for _ in 0..dist {
        let mut next_queue = HashSet::new();
        for (x, y) in queue {
            if !visited.insert((x, y)) {
                continue;
            }

            for nv in [(x + 1, y), (x, y + 1), (x - 1, y), (x, y - 1)] {
                if visited.contains(&nv) {
                    continue;
                }
                next_queue.insert(nv);
            }
        }
        queue = next_queue;
    }

    queue
}
