use std::collections::{HashMap, HashSet};

use nalgebra::{DMatrix, DVector};

use crate::Operation::{Between, Def, Projection, Relative};

enum Operation {
    Def(i64, i64),
    Relative(String, i64, i64),
    Between(String, String),
    Projection(String, String),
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

    let mut index = HashMap::new();
    for (name, op) in &ops {
        let mut index_len = index.len();
        index.entry(name.clone()).or_insert(index_len);

        match &op {
            Relative(from, dx, dy) => {
                index_len = index.len();
                index.entry(from.clone()).or_insert(index_len);
            }
            Between(l, r) => {
                index_len = index.len();
                index.entry(l.clone()).or_insert(index_len);
                index_len = index.len();
                index.entry(r.clone()).or_insert(index_len);
            }
            _ => {}
        };
    }

    let mut rows_x = Vec::new();
    let mut ans_x = Vec::new();
    let mut rows_y = Vec::new();
    let mut ans_y = Vec::new();
    for (name, op) in ops {
        match &op {
            Def(x, y) => {
                let mut vec_x = Vec::new();
                vec_x.resize(index.len(), 0);
                vec_x[index[&name]] = 1;
                rows_x.push(vec_x);
                ans_x.push(*x);

                let mut vec_y = Vec::new();
                vec_y.resize(index.len(), 0);
                vec_y[index[&name]] = 1;
                rows_y.push(vec_y);
                ans_y.push(*y);
            }
            Relative(from, dx, dy) => {
                let mut vec_x = Vec::new();
                vec_x.resize(index.len(), 0);
                vec_x[index[&name]] = 1;
                vec_x[index[from]] = -1;
                rows_x.push(vec_x);
                ans_x.push(*dx);

                let mut vec_y = Vec::new();
                vec_y.resize(index.len(), 0);
                vec_y[index[&name]] = 1;
                vec_y[index[from]] = -1;
                rows_y.push(vec_y);
                ans_y.push(*dy);
            }
            Between(l, r) => {
                let mut vec_x = Vec::new();
                vec_x.resize(index.len(), 0);
                vec_x[index[&name]] = 2;
                vec_x[index[l]] = -1;
                vec_x[index[r]] = -1;
                rows_x.push(vec_x);
                ans_x.push(0);

                let mut vec_y = Vec::new();
                vec_y.resize(index.len(), 0);
                vec_y[index[&name]] = 2;
                vec_y[index[l]] = -1;
                vec_y[index[r]] = -1;
                rows_y.push(vec_y);
                ans_y.push(0);
            }
            _ => {}
        };
    }

    let xm = DMatrix::<f64>::from_row_iterator(
        rows_x.len(),
        index.len(),
        rows_x
            .into_iter()
            .flat_map(|x| x.into_iter().map(|x| x as f64)),
    );

    let xv = DVector::from_iterator(ans_x.len(), ans_x.into_iter().map(|x| x as f64));

    let solution_x = xm
        .svd(true, true)
        .solve(&xv, 1e-10)
        .expect("should be somehow solved");

    println!("SHOVEL {:?}", solution_x[index["SHOVEL"]]);
    println!("X {:?}", solution_x[index["X"]]);

    let ym = DMatrix::<f64>::from_row_iterator(
        rows_y.len(),
        index.len(),
        rows_y
            .into_iter()
            .flat_map(|x| x.into_iter().map(|x| x as f64)),
    );

    let yv = DVector::from_iterator(ans_y.len(), ans_y.into_iter().map(|x| x as f64));

    let solution_y = ym
        .svd(true, true)
        .solve(&yv, 1e-10)
        .expect("should be somehow solved");

    println!("SHOVEL {:?}", solution_y[index["SHOVEL"]]);
    println!("X {:?}", solution_y[index["X"]]);
}
