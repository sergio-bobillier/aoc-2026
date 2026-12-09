use std::{fs, path::PathBuf};
use std::collections::HashMap;

const WAYPOINTS:&str = "oygbvr";
//                           ^
// Beause the robot's starting node is not counted as a movement.

/// The waypoints ordered from fartest to closest when the starting point is 'r'
const ORDERED_WAYPOINTS: [char; 6] = ['r', 'v', 'b', 'g', 'y', 'o'];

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

  // Rearanging the program to make the robot travel as far as possible.

  let mut waypoints: HashMap<char, usize> = HashMap::new();

  for char in ORDERED_WAYPOINTS {
    waypoints.insert(char, 0);
  }

  for char in program.chars() {
    if let Some(v) = waypoints.get_mut(&char) {
      *v += 1;
    } else {
      panic!("Unrecognized character in program: {}", char)
    }
  }

  let mut new_program: Vec<char> = Vec::new();

  for char in ORDERED_WAYPOINTS {

    if let Some(size) = waypoints.get(&char) {
      if *size < 1 {
        continue;
      }

      new_program.extend(vec![char; *size]);
    }
  }

  for char in new_program {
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
