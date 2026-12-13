use std::collections::HashSet;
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

    pub fn location(&self, vertex: &Vertex) -> Option<usize> {
        if vertex.x < 0 || vertex.y < 0 {
            return None;
        }

        let x = vertex.x as usize;
        let y = vertex.y as usize;

        if x >= self.width || y >= self.height {
            return None;
        }

        Some((y * self.width) + x)
    }

    fn try_get(&self, vertex: &Vertex) -> Option<char> {
        let location = self.location(vertex)?;
        Some(self.vector[location])
    }

    fn get(&self, vertex: &Vertex) -> char {
        self.try_get(vertex).expect(
            &format!(
                "Could not get character from point ({}, {}). \
                The map has size: {}x{}", vertex.x, vertex.y, self.width, self.height
            )
        )
    }
}

#[derive(Debug)]
struct Vertex {
    pub x: i32,
    pub y: i32
}

impl Vertex {
    fn from_usize(x: usize, y: usize) -> Self {
        Self { x: x as i32, y: y as i32 }
    }
}

fn count_aligned_squares(map: String) -> u32 {
    let vectorized_map = VectorizedMap::new(map);

    let map_height = vectorized_map.height();
    let map_width = vectorized_map.width();

    let mut squares_count:u32 = 0;

    for y in 0..map_height {
        for x in 0..map_width {
            let first_vertex = Vertex::from_usize(x, y);
            if !(vectorized_map.get(&first_vertex) == '#') { continue } // Skip everything that isn't a tree

            let w_left = map_width - x;

            for delta in 1..w_left {
                let second_vertex = Vertex::from_usize(
                    x + delta,
                    y
                );

                if !(vectorized_map.get(&second_vertex) == '#') { continue } // Skip everything that isn't a tree

                let h_left = (map_height - 1) - y;

                if delta > h_left {
                    // There is not enough room towards the bottom available for
                    // a square with the calculated width to fit, hence we can
                    // stop looking.
                    break;
                }

                let third_vertex = Vertex::from_usize(
                    x + delta,
                    y + delta
                );

                if !(vectorized_map.get(&third_vertex) == '#') {
                    // There isn't a tree in the calculated bottom-right corner
                    continue;
                }

                let fourth_vertex = Vertex::from_usize(
                    x,
                    y + delta
                );

                if vectorized_map.get(&fourth_vertex) == '#' {
                    squares_count += 1;
                }
            }
        }
    }

    squares_count
}

fn scan(vectorized_map: &VectorizedMap, first_vertex: Vertex, h_left: usize, map_width: usize) -> usize {
    let mut found_squares = 0;
    let h_left = h_left as i32;
    let x_start = 0 - first_vertex.x;
    let x_max = map_width as i32 - first_vertex.x;

    for delta_y in 1..h_left {
        for delta_x in x_start..x_max {
            let second_vertex = Vertex {
                x: first_vertex.x + delta_x, y: first_vertex.y + delta_y
            };

            if !(vectorized_map.get(&second_vertex) == '#') {
                continue // Skip everything that isn't a tree
            }

            let y = second_vertex.y + delta_x;
            if y < first_vertex.y { continue }

            let third_vertex = Vertex {
                x: second_vertex.x - delta_y,
                y: y
            };

            // Skip if the vertex is outside of the map or is not a tree
            match vectorized_map.try_get(&third_vertex) {
                Some(char) =>  if !(char == '#') { continue },
                None => continue
            }

            let y = third_vertex.y - delta_y;
            if y < first_vertex.y { continue }

            let fourth_vertex = Vertex {
                x: third_vertex.x - delta_x,
                y: y
            };

            // Skip if the vertex is outside of the map or is not a tree
            match vectorized_map.try_get(&fourth_vertex) {
                Some(char) =>  if !(char == '#') { continue },
                None => continue
            }

            found_squares += 1;
        }
    }

    found_squares
}

fn count_rotated_squares(map: String) -> usize {
    let vectorized_map = VectorizedMap::new(map);

    let map_height = vectorized_map.height();
    let map_width = vectorized_map.width();

    let mut found_squares: usize = 0;

    for y in 0..map_height {
        for x in 0..map_width {
            let first_vertex = Vertex::from_usize(x, y);

            if !(vectorized_map.get(&first_vertex) == '#') { continue } // Skip everything that isn't a tree

            let h_left = map_height - y;

            found_squares += scan(&vectorized_map, first_vertex, h_left, map_width)
        }
    }

    found_squares
}

fn main() {
    let input_path = PathBuf::from("input/input.txt");
    let input = read_to_string(&input_path).expect(&format!("Could not read the input file: {:?}", input_path));

    println!("The map contains {} rotated squares", count_rotated_squares(input));
}

#[cfg(test)]
mod tests;
