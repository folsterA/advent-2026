use std::env;
use std::fs;
use std::vec::Vec;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().collect();
    let file_path = &args[1];

    let tree_map = fs::read_to_string(file_path);
    let mut tree_list = Vec::new();

    // gather the list of trees and their coordinates together
    let mut n = 0;
    for (i, line) in tree_map?.lines().enumerate() {
        if n < line.len() {
            n = line.len();
        }
        for (j, spot) in line.chars().enumerate() {
            if spot == '#' {
                tree_list.push((i, j));
            }
        }
    }

    // println!("{:?}", tree_list);

    let mut num_squares = 0;

    // check each tree and a each tree somewhere ahead of it in both row and column
    for i in 0..n {
        for j in 0..n {
            if !(tree_list.contains(&(i, j))) {
                continue;
            }

            for k in i + 1..n {
                for l in j + 1..n {
                    if !(tree_list.contains(&(k, l))) {
                        continue;
                    }

                    // if the distance between i and k and the distance between l and j is the same
                    if (k - i) != (l - j) {
                        continue;
                    }

                    // and if tree(i, l) and tree(k, j) exists, then we have a square
                    if tree_list.contains(&(i, l)) && tree_list.contains(&(k, j)) {
                        num_squares += 1;
                    }
                }
            }
        }
    }

    println!("There are {} squares.", num_squares);
    Ok(())
}
