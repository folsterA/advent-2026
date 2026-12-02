use std::collections::HashMap;
use std::fs;
use std::vec::Vec;

fn main() {
    let data: Vec<u8> = fs::read("day-1/input.txt").unwrap();
    let mut number_string: String = "".to_owned();
    let mut map = HashMap::new();
    for byte in data {
        if let Some(character) = char::from_u32(byte as u32) {
            if character == '\n' {
                let number = number_string.parse::<u32>().unwrap();
                if let Some(occurrences) = map.get(&number) {
                    map.insert(number, occurrences + 1);
                } else {
                    map.insert(number, 1);
                }
                number_string.clear();
            } else {
                number_string.push(character);
            }
        }
    }

    let mut entries: Vec<_> = map.into_iter().collect();
    // entries.sort_by(|a, b| b.1.cmp(&a.1));
    entries.sort_by(|a, b| a.1.cmp(&b.1));
    let mut multiplier = 1;
    for i in 0..3 {
        let entry = entries[i];
        multiplier *= entry.0;
    }
    println!("{}", multiplier);
}
