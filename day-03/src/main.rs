use std::path::PathBuf;
use std::fs::read_to_string;
use std::rc::Rc;

struct VectorizedMap {
    vector: Rc<Vec<char>>,
    height: usize,
    width: usize,
}

impl VectorizedMap {
    fn new(map: String) -> Self {
        let mut map_vec: Vec<char> = Vec::new();
        let mut width: Option<usize> = None;
        let mut height: usize = 0;

        for line in map.lines() {
            let trimmed_line = line.trim();
            let length = trimmed_line.len();

            if let Some(width) = width {
                if length != width {
                    panic!(
                        "A line with a different width: {} was found in the map. Lines so far have been: {}",
                        length, width
                    );
                }
            } else {
                width = Some(length);
            }

            map_vec.extend(trimmed_line.chars());
            height += 1;
        }

        let width = width.expect("width should be known at this point");

        Self { vector: Rc::new(map_vec), height: height, width: width}
    }

    fn height(&self) -> usize {
        self.height
    }

    fn width(&self) -> usize {
        self.width
    }

    fn get(&self, x: usize, y: usize) -> char {
        if x >= self.width {
            panic!("x is out of bounds: {}, must be < {}", x, self.width);
        }

        if y >= self.height {
            panic!("y is out of bounds: {}, must be < {}", x, self.height);
        }

        let location = (y * self.width) + x;
        self.vector[location]
    }
}

fn count_aligned_squares(map: String) -> u32 {
    let vectorized_map = VectorizedMap::new(map);

    let map_height = vectorized_map.height();
    let map_width = vectorized_map.width();

    let mut squares_count:u32 = 0;

    for y in 0..map_height {
        for x in 0..map_width {
            if !(vectorized_map.get(x, y) == '#') { continue } // Skip everything that isn't a tree

            let w_left = map_width - x;

            for delta in 1..w_left {
                if !(vectorized_map.get(x + delta, y) == '#') { continue } // Skip everything that isn't a tree

                let h_left = (map_height - 1) - y;

                if delta > h_left {
                    // There is not enough room towards the bottom available for
                    // a square with the calculated width to fit, hence we can
                    // stop looking.
                    break;
                }

                if !(vectorized_map.get(x + delta, y + delta) == '#') {
                    // There isn't a tree in the calculated bottom-right corner
                    continue;
                }

                if vectorized_map.get(x, y + delta) == '#' {
                    squares_count += 1;
                }
            }
        }
    }

    squares_count
}

fn main() {
    let input_path = PathBuf::from("input/input.txt");
    let input = read_to_string(&input_path).expect(&format!("Could not read the input file: {:?}", input_path));

    println!("The map contains {} aligned squares", count_aligned_squares(input));
}

#[cfg(test)]
mod tests;
