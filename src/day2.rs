use std::fs;
use std::io;

pub fn run() -> io::Result<()> {
    // Part 1
    let mut waypoints = "roygbv".chars().cycle();
    waypoints.next(); // robot starts on the first red
    let input = fs::read_to_string("day2.txt")?;

    let mut distance = 0_usize;
    for c in input.trim().chars() {
        distance += waypoints.by_ref().take_while(|w| c != *w).count() + 1;
    }

    println!("Results: {}", distance);

    Ok(())
}
