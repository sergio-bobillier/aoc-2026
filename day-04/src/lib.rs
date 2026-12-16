use itertools::Itertools;
use rand::seq::IndexedRandom;
use regex::Regex;
use std::collections::HashSet;

fn probe(characters: Vec<char>, target: &Regex, target_length: usize) -> Option<String> {
    let characters_count = characters.len();
    let candidates = characters.into_iter().permutations(characters_count);

    for candidate in candidates {
        let base_string: String = candidate.clone().into_iter().collect();

        let candidate_string: String = candidate.into_iter().cycle().take(target_length).collect();

        if target.is_match(&candidate_string) {
            return Some(base_string);
        }
    }

    None
}

fn probe_with_wildcards(mut characters: Vec<char>, target: &Regex, target_length: usize, wildcards: usize) -> Option<String> {
    let mut wildcards_left = wildcards;

    let original_length = characters.len();
    let mut length = 1;

    while wildcards_left > 0 {
        let extras: Vec<Vec<char>> = characters.clone().into_iter().permutations(length).collect();

        for extra in extras {
            characters.extend(extra);

            if let Some(string) = probe(characters.clone(), &target, target_length) {
                return Some(string);
            }

            characters.truncate(original_length);
        }

        length += 1;
        wildcards_left -= 1;
    }

    None
}

pub fn instructions_for(barcode_string: &str) -> String {
    let mut target_source = String::new();
    let mut characters: HashSet<char> = HashSet::new();
    let mut all_characters: Vec<char> = Vec::new();
    let mut wildcards: usize = 0;

    let target_length = barcode_string.len();

    for char in barcode_string.chars() {
        if char == '?' {
            target_source.push('.');
            wildcards += 1;
            continue;
        }

        characters.insert(char);
        all_characters.push(char);
        target_source.push(char);
    }

    if characters.len() == barcode_string.len() {
        return String::from(barcode_string);
    }

    if characters.is_empty() {
        return String::from("r");
    }

    if characters.len() == 1 {
        return characters.into_iter().collect::<String>();
    }

    let target = Regex::new(&target_source).expect(&format!(
        "Could not generate a Regexp from {}",
        barcode_string
    ));

    let characters = characters.into_iter().collect::<Vec<char>>();

    if let Some(string) = probe(characters.clone(), &target, target_length) {
        println!("Input: {} -> Simple probing: {}", barcode_string, string);
        return string;
    }

    if wildcards > 0 {
        if let Some(string) = probe_with_wildcards(characters.clone(), &target, target_length, wildcards) {
            println!("Input: {} -> Probing with wildcards: {}", barcode_string, string);
            return string;
        }
    }

    if let Some(string) = probe(all_characters.clone(), &target, target_length) {
        println!("Input: {} -> Simple probing with repetitions: {}", barcode_string, string);
        return string;
    }

    if wildcards > 0 {
        if let Some(string) = probe_with_wildcards(all_characters.clone(), &target, target_length, wildcards) {
            println!("Input: {} -> Probing with wildcards and repetitions: {}", barcode_string, string);
            return string;
        }
    }

    let mut rng = rand::rng();

    let random_char = format!(
        "{}",
        characters
            .choose(&mut rng)
            .expect("There should be at least one character to choose")
            .clone()
    );

    let string = String::from(barcode_string).replace('?', &random_char);
    println!("Input: {} -> Substitution: {}", barcode_string, string);
    string
}
