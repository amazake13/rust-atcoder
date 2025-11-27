// -*- coding:utf-8-unix -*-

use proconio::input;

fn main() {
    input! {
        n: usize,
        m: usize,
        a: [u32; n],
    }

    let total: u32 = a.iter().sum();

    for i in 0..n {
        let sum_without_i = total - a[i];
        if sum_without_i == (m as u32) {
            println!("Yes");
            return;
        }
    }
    println!("No");
}
