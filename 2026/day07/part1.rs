use std::collections::{HashMap, HashSet};

use crate::Operation::{Between, Def, Relative};

enum Operation {
    Def(i64, i64),
    Relative(String, i64, i64),
    Between(String, String),
}

fn main() {
    let ops = std::fs::read_to_string("day07.txt")
        .expect("Happy Christmas!!!")
        .lines()
        .map(|line| {
            let (name, right) = line.split_once(" is ").unwrap();
            if right.starts_with("at ") {
                let (x, y) = right.trim_prefix("at ").split_once(",").unwrap();
                (
                    name.to_string(),
                    Def(x.parse::<i64>().unwrap(), y.parse::<i64>().unwrap()),
                )
            } else if right.starts_with("between ") {
                let (a, b) = right.trim_prefix("between ").split_once(" and ").unwrap();
                (name.to_string(), Between(a.to_string(), b.to_string()))
            } else {
                let (coord, from) = right.split_once(" from ").unwrap();
                let (x, y) = coord.split_once(",").unwrap();
                (
                    name.to_string(),
                    Relative(
                        from.to_string(),
                        x.parse::<i64>().unwrap(),
                        y.parse::<i64>().unwrap(),
                    ),
                )
            }
        })
        .collect::<Vec<_>>();

    let mut cache = HashMap::new();
    let mut ops_hs = HashMap::new();
    for op in ops {
        ops_hs.insert(op.0, op.1);
    }

    println!("{:?}", calc("SHOVEL", &mut cache, &ops_hs));
}

fn calc<'a>(
    name: &'a str,
    hs: &mut HashMap<&'a str, (i64, i64)>,
    ops: &'a HashMap<String, Operation>,
) -> (i64, i64) {
    if hs.contains_key(&name) {
        return hs[&name];
    }

    let res = match &ops[name] {
        Def(x, y) => (*x, *y),
        Relative(from, dx, dy) => {
            let (x, y) = calc(&from, hs, ops);
            (x + dx, y + dy)
        }
        Between(l, r) => {
            let lv = calc(l, hs, ops);
            let rv = calc(r, hs, ops);
            ((lv.0 + rv.0) / 2, (lv.1 + rv.1) / 2)
        }
    };

    hs.insert(&name, res);
    res
}
