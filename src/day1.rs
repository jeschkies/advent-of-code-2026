use std::collections::HashMap;
use std::fs::File;
use std::io::{self, BufReader, prelude::*};

pub fn run() -> io::Result<()> {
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
