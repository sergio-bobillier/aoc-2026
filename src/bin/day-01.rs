use std::cmp::Ordering;
use std::fs::read_to_string;
use std::path::PathBuf;
use std::collections::HashMap;

use crate::SortDirection::{Ascending, Descending};

enum SortDirection {
    Ascending,
    Descending
}

fn sort_entries(vector: &mut Vec<(u32, u32)>, direction: SortDirection) {
    let order = match direction {
        Ascending => (Ordering::Greater, Ordering::Less),
        Descending => (Ordering::Less, Ordering::Greater)
    };

    vector.sort_by(|(_k1, v1), (_k2, v2)| {
        if v1 > v2 {
            order.0
        } else if v1 < v2 {
            order.1
        } else {
            Ordering::Equal
        }
    })
}

fn main() {
    let input_path = PathBuf::from("input/day-01.txt");

    let input = read_to_string(&input_path)
        .expect(&format!("Failed to read input file: {:?}", input_path));

    let mut ids: HashMap<u32, u32> = HashMap::new();

    for line in input.lines() {
        let id: u32 = line.parse()
            .expect(&format!("Failed to parse {} as Integer(u32)", line));

        match ids.get(&id) {
            Some(freq) => {
                ids.insert(id, *freq + 1);
            },
            None => {
                ids.insert(id, 1);
            }
        }
    }

    let mut entries: Vec<(u32, u32)> = Vec::new();

    for entry in ids {
        entries.push(entry);
    }

    sort_entries(&mut entries, SortDirection::Ascending);

    let mut product:u32 = 1;

    for (id, freq) in entries.into_iter().take(3) {
        product *= id
    }

    println!("The product is: {}", product);
}
