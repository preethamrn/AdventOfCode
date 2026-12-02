use std::collections::HashMap;
use std::error::Error;
use std::fs;
use std::io;

fn main() -> Result<(), Box<dyn Error>> {
    let content = fs::read_to_string("1/in.txt")?;

    let items: Vec<i32> = content
        .lines()
        .filter_map(|line| line.trim().parse::<i32>().ok())
        .collect();

    let mut counts = HashMap::new();
    for i in items {
        *counts.entry(i).or_insert(0) += 1;
    }

    let mut count_items = Vec::new();
    for (i, c) in counts.iter() {
        count_items.push((c, i));
    }
    // count_items.sort_by(|a, b| b.cmp(a)); // part 1
    count_items.sort_by(|a, b| a.cmp(b));

    let mut result = 1;
    for i in 0..3 {
        result *= count_items[i].1;
    }
    println!("{}", result);
    Ok(())
}
