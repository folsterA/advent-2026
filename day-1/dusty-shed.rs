use std::collections::HashMap;
use std::env;
use std::fs;
use std::vec::Vec;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().collect();
    let file_path = &args[1];

    let data = fs::read_to_string(file_path)?;

    let mut map = HashMap::new();
    for n in data.lines().map(str::parse::<u32>) {
        let n = n?;
        *map.entry(n).or_insert(0) += 1;
    }

    let mut entries: Vec<_> = map.into_iter().collect();
    entries.sort_by(|a, b| a.1.cmp(&b.1));
    let mut max_product = 1;
    let mut min_product = 1;
    for i in 0..3 {
        max_product *= entries[i].0;
        min_product *= entries[entries.len() - 1 - i].0;
    }
    println!("The top 3 ids have a combined product of:\t{}", max_product);
    println!(
        "The bottom 3 ids have a combined product of:\t{}",
        min_product
    );

    Ok(())
}
