fn main() {
    let res = std::fs::read_to_string("day11.txt")
        .expect("Happy Christmas!!!")
        .lines()
        .fold(2026, |acc, line| {
            let (eq, expr) = match line.split_once(" if ") {
                Some((lhs, rhs)) => {
                    let expr = if rhs.starts_with("acc < ") {
                        acc < rhs.trim_prefix("acc < ").parse::<i64>().unwrap()
                    } else {
                        acc > rhs.trim_prefix("acc > ").parse::<i64>().unwrap()
                    };
                    (lhs, expr)
                }
                None => (line, true),
            };

            if !expr {
                return acc;
            }

            if eq.starts_with("acc = acc + ") {
                let x = eq.trim_prefix("acc = acc + ").parse::<i64>().unwrap();
                acc + x
            } else {
                let x = eq
                    .trim_prefix("acc = ")
                    .trim_suffix(" - acc")
                    .parse::<i64>()
                    .unwrap();
                x - acc
            }
        });

    println!("{}", res);
}
