use std::collections::HashSet;
use std::fs;
use std::io;

pub fn run() -> io::Result<()> {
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
