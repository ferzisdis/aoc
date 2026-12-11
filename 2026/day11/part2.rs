use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashSet},
};

fn main() {
    let mut init = BinaryHeap::new();
    init.push(Reverse((2026, 2026)));
    let res = std::fs::read_to_string("day11.txt")
        .expect("Happy Christmas!!!")
        .lines()
        .rev()
        .fold(init, |mut bh, line| {
            println!("iter cnt {}", bh.len());
            let mut new = BinaryHeap::new();
            while let Some(Reverse((l, r))) = bh.pop() {
                let (eq, expr) = match line.split_once(" if ") {
                    Some((lhs, rhs)) => (lhs, rhs),
                    None => (line, ""),
                };

                if expr.len() > 0 {
                    if expr.starts_with("acc < ") {
                        let x = expr.trim_prefix("acc < ").parse::<i64>().unwrap();
                        // num >=
                        if l >= x {
                            new.push(Reverse((l, r)));
                        } else if r >= x {
                            new.push(Reverse((x, r)));
                        }
                    } else {
                        let x = expr.trim_prefix("acc > ").parse::<i64>().unwrap();
                        // num <=
                        if r <= x {
                            new.push(Reverse((l, r)));
                        } else if l <= x {
                            new.push(Reverse((l, x)));
                        }
                    };
                }

                let (new_l, new_r) = if eq.starts_with("acc = acc + ") {
                    let x = eq.trim_prefix("acc = acc + ").parse::<i64>().unwrap();
                    (l - x, r - x)
                } else {
                    let x = eq
                        .trim_prefix("acc = ")
                        .trim_suffix(" - acc")
                        .parse::<i64>()
                        .unwrap();
                    (x - r, x - l)
                };
                assert!(new_l <= new_r, "{} <= {}", new_l, new_r);

                if expr.len() > 0 {
                    if expr.starts_with("acc < ") {
                        let x = expr.trim_prefix("acc < ").parse::<i64>().unwrap();
                        // new_num <
                        if new_r < x {
                            new.push(Reverse((new_l, new_r)));
                        } else if new_l < x {
                            new.push(Reverse((new_l, x - 1)));
                        }
                    } else {
                        let x = expr.trim_prefix("acc > ").parse::<i64>().unwrap();
                        // new_num >
                        if new_l > x {
                            new.push(Reverse((new_l, new_r)));
                        } else if new_r > x {
                            new.push(Reverse((x + 1, new_r)));
                        }
                    };
                } else {
                    new.push(Reverse((new_l, new_r)));
                }
            }

            let mut prev: Option<(i64, i64)> = None;
            while let Some(Reverse(new)) = new.pop() {
                assert!(new.0 <= new.1, "{} <= {}", new.0, new.1);
                prev = if let Some(prev) = prev {
                    if prev.1 + 1 < new.0 {
                        bh.push(Reverse(prev));
                        Some(new)
                    } else {
                        Some((prev.0, prev.1.max(new.1)))
                    }
                } else {
                    Some(new)
                };
            }
            if let Some(prev) = prev {
                bh.push(Reverse(prev));
            }

            bh
        })
        .iter()
        .map(|Reverse((l, r))| (r - l + 1) as u128)
        .sum::<u128>();

    println!("{}", res);
}
