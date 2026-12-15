use std::fs::read_to_string;
use std::path::PathBuf;

use day_04::instructions_for;

fn main() {
    let input_path = PathBuf::from("input/input.txt");
    let input =
        read_to_string(&input_path).expect(&format!("Could not read input from {:?}", input_path));

    let mut instructions_count: usize = 0;

    for line in input.lines() {
        instructions_count += instructions_for(line).len();
    }

    println!("Total instructions: {}", instructions_count);
}

#[cfg(test)]
mod tests;
