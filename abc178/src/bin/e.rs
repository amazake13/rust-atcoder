use std::cmp::max;

use proconio::input;

fn main() {
    input! {
        n: usize,
        points: [(i64, i64); n]
    }

    // マンハッタン距離を扱いやすくするために全ての点を45度回転
    let (xs, ys): (Vec<i64>, Vec<i64>) = points.iter().map(|&(x, y)| (x + y, x - y)).unzip();

    let max_x = xs.iter().max().unwrap();
    let min_x = xs.iter().min().unwrap();
    let max_y = ys.iter().max().unwrap();
    let min_y = ys.iter().min().unwrap();

    let ans = max(max_x - min_x, max_y - min_y);
    println!("{}", ans);
}
