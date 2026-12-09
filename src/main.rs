use std::collections::{HashMap, HashSet};
use std::default;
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

fn day_3() -> io::Result<()> {
    let input = fs::read_to_string("day3.txt")?;

    // Trees at position x,y
    let mut trees: HashSet<(i32, i32)> = HashSet::new();
    let mut square_count = 0;
    for (y, line) in input.lines().enumerate() {
        for (x, c) in line.chars().enumerate() {
            if c != '#' {
                continue;
            }
            trees.insert((x as i32, y as i32));
            // Part 1
            /*
            for s in 1..=x.min(y) {
                if trees.contains(&(x - s, y))
                    && trees.contains(&(x, y - s))
                    && trees.contains(&(x - s, y - s))
                {
                    square_count += 1;
                }
            }
            */
        }
    }

    // Part 2
    for a in &trees {
        for b in &trees {
            if a == b {
                continue;
            }
            let (dx, dy) = (b.0 - a.0, b.1 - a.1);
            let r = (-dy, dx);
            let c = (b.0 + r.0, b.1 + r.1);
            let d = (a.0 + r.0, a.1 + r.1);
            if trees.contains(&c) && trees.contains(&d) {
                square_count += 1;
            }
        }
    }

    square_count /= 4;

    println!("Results: {}", square_count);

    Ok(())
}

fn main() -> io::Result<()> {
    day_3()
}
