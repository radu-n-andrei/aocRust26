use std::collections::HashMap;
use std::fs;

fn top_3_product(v: &Vec<(&str, &i32)>) -> i32 {
    v.iter()
        .take(3)
        .map(|x| (*x).0.parse::<i32>().expect("NOT AN INT"))
        .reduce(|a, b| a * b)
        .unwrap_or(0i32)
}

fn sol(map: HashMap<&str, i32>) -> () {
    let mut x: Vec<(&str, &i32)> = map.iter().map(|x| (*x.0, x.1)).collect();
    x.sort_by(|x, y| (*y).1.cmp((*x).1));
    println!("SOL 1 {}", top_3_product(&x));
    x.reverse();
    println!("SOL 2 {}", top_3_product(&x));
}

fn main() {
    let input =
        fs::read_to_string("src/inputs/day1.in").expect("Should have been able to read the file");
    let contents = input.split("\n").fold(HashMap::new(), |mut acc, x| {
        let count: &i32 = acc.get(x).unwrap_or(&0i32);
        acc.insert(x, *count + 1);
        acc
    });
    println!("{:?}", sol(contents));
}
