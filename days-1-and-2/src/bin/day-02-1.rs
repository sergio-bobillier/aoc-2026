use std::{fs, path::PathBuf};

const WAYPOINTS:&str = "oygbvr";
//                           ^
// Beause the robot's starting node is not counted as a movement.

fn main() {
  let input_file_path = PathBuf::from("input/day-02.txt");

  let input = fs::read_to_string(&input_file_path)
    .expect(&format!("Failed to read input from #{:?}", input_file_path));

  let mut input_lines = input.lines();

  let program = input_lines.next()
    .expect("Expected at least one line of program in the input file but there were none");

  if let Some(line) = input_lines.next() {
    panic!(
      "Expected only one line of program, but there are at least 2, the second line is:\n    {}",
      line
    )
  }

  let waypoint_chars = WAYPOINTS.chars().collect::<Vec<char>>();

  let mut path = WAYPOINTS.chars().cycle();
  let mut distance = 0;

  for char in program.chars() {
    if !(waypoint_chars.contains(&char)) {
      panic!("Unrecognized character in program: {}", char)
    }

    loop {
      let next_waypoint = path.next().expect("Should be endless (because of cycle)");

      distance += 1;

      if next_waypoint == char {
        break;
      }
    }
  }

  println!("Total traveled distance: {}", distance);
}
