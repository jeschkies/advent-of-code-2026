use std::collections::HashMap;
use std::fs::{self, File};
use std::io::{self, BufReader, prelude::*};

fn day_1() -> io::Result<()> {
    let file = File::open("day1.txt")?;
    let reader = BufReader::new(file);

    let nums: Vec<i32> = reader
        .lines()
        .map(|line| {
            line?
                .trim()
                .parse::<i32>()
                .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))
        })
        .collect::<io::Result<_>>()?;

    let mut counts: HashMap<i32, usize> = HashMap::new();
    for n in &nums {
        *counts.entry(*n).or_insert(0) += 1;
    }

    let mut pairs: Vec<_> = counts.into_iter().collect();
    //Part 1
    //pairs.sort_by_key(|&(_, count)| std::cmp::Reverse(count));

    //Part 2
    pairs.sort_by_key(|&(_, count)| count);

    let result: i32 = pairs.iter().take(3).map(|&(n, _)| n).product();

    println!("Results: {}", result);

    Ok(())
}

fn day_2() -> io::Result<()> {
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

fn main() -> io::Result<()> {
    day_2()
}
