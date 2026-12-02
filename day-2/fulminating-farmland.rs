use std::collections::HashMap;
use std::env;
use std::fs;
use std::vec::Vec;

const WAYPOINT_ORDER: &'static str = "roygbv";

fn get_distance(current_index: usize, next_index: usize) -> usize {
    let mut x = next_index;
    if next_index <= current_index {
        x = next_index + WAYPOINT_ORDER.len();
    }

    x - current_index
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().collect();
    let file_path = &args[1];

    // create a hashmap of the waypoint order
    let waypoint_map: HashMap<_, _> = WAYPOINT_ORDER
        .chars()
        .enumerate()
        .map(|(i, c)| (c, i))
        .collect();

    let mut program = fs::read_to_string(file_path)?;
    let mut current_waypoint = 'r';
    let mut distance_traveled = 0;

    // maximize the distance AND calculate distance
    // for every character that was in the program
    let program_len = program.len();
    for _i in 0..program_len {
        // find the waypoint in the old program with the biggest distance
        let mut biggest_index = (0, 'r', 0);

        let current_index = *waypoint_map
            .get(&current_waypoint)
            .ok_or("Cannot get waypoint")?;

        for (index, waypoint) in program.chars().enumerate() {
            let next_index = *waypoint_map.get(&waypoint).ok_or("Cannot get waypoint")?;
            let distance = get_distance(current_index, next_index);
            if distance > biggest_index.2 {
                biggest_index = (index, waypoint, distance);
                if distance == WAYPOINT_ORDER.len() {
                    break;
                }
            }
        }

        // remove that waypoint from the program
        program.remove(biggest_index.0);

        // add it to the current waypoint
        current_waypoint = biggest_index.1;
        distance_traveled += biggest_index.2;
    }

    println!("Distance traveled: {}", distance_traveled);
    Ok(())
}
