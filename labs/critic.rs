// Toy method switch, not a cognitive or clinical model.
fn solve(stalls: &[bool], limit: usize, cost: usize) -> (&'static str, usize) {
    let mut spent = 0;
    for &bad in stalls {
        spent += 1;
        if !bad {
            return ("direct", spent);
        }
        if spent == limit {
            return ("alternate", spent + cost);
        }
    }
    ("alternate", spent + cost)
}

fn test() {
    let mut count = 0;
    for n in 0..=8 {
        for mask in 0..(1usize << n) {
            let trace: Vec<_> = (0..n).map(|i| mask & (1 << i) != 0).collect();
            for limit in 1..=6 {
                let visible = &trace[..trace.len().min(limit)];
                let expected = match visible.iter().position(|&bad| !bad) {
                    Some(i) => ("direct", i + 1),
                    None => ("alternate", visible.len() + 3),
                };
                assert_eq!(solve(&trace, limit, 3), expected);
                count += 1;
            }
        }
    }
    println!("{count} switch comparisons passed");
}

fn main() {
    if std::env::args().skip(1).eq(["--test".to_string()]) {
        test();
    } else {
        for limit in [2, 4] {
            let (method, ticks) = solve(&[true, true, true, false], limit, 3);
            println!("limit={limit} method={method} ticks={ticks}");
        }
    }
}
