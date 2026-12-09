use std::fs;
use std::io;

/// Fewest instructions needed to print `barcode`, where '?' matches any color.
/// Examples: "rgbrgbrgbr" -> 3, "?rv" -> 2, "o??v???y" -> 5, "???" -> 1.
fn min_instructions(barcode: &str) -> usize {
    // Loop through instruction length
    'outer: for p in 1..=barcode.len() {
        // check if positions match. E.g. for p = 2 positions 1,3,5 must be the same ignoring '?'.
        // And positions 2,4,6 must be the same.
        let mut instructions = vec!['?'; p];

        for (i, c) in barcode.chars().enumerate() {
            if c == '?' {
                continue;
            }
            match instructions[i % p] {
                '?' => instructions[i % p] = c,
                other if other != c => continue 'outer,
                _ => (),
            }
        }

        return p;
    }

    barcode.len()
}

pub fn run() -> io::Result<()> {
    let input = fs::read_to_string("day4.txt")?;
    // Part 1
    //let instructions: usize = input.lines().map(min_instructions).sum();

    // Part 2
    let barcode: String = input.lines().collect();

    println!("Results: {}", min_instructions(&barcode));

    Ok(())
}
