use std::collections::HashMap;
// use std::fs::File;
// use std::io::{self, BufRead, BufReader};
use termprint as tp;

// const WORD_FILE: &str = "data/words_alpha.txt";
const WORDS: &str = include_str!("../data/words_alpha.txt");

// fn read_word_list(path: &str) -> io::Result<Vec<Vec<char>>> {
//     let file = File::open(path)?;
//     let reader = BufReader::new(file);
//     let words = reader
//         .lines()
//         .filter_map(|line| line.ok())
//         .map(|line| line.chars().collect())
//         .collect::<Vec<Vec<char>>>();
//     Ok(words)
// }

fn filter_by_letters(words: &[Vec<char>], allowed_letters: &[char]) -> Vec<Vec<char>> {
    let mut allowed_counts = HashMap::new();
    for &c in allowed_letters {
        *allowed_counts.entry(c).or_insert(0) += 1;
    }

    words
        .iter()
        .filter(|word| {
            let mut word_counts = HashMap::new();
            for &c in word.iter() {
                if !allowed_counts.contains_key(&c) {
                    return false;
                }
                *word_counts.entry(c).or_insert(0) += 1;
                if word_counts[&c] > allowed_counts[&c] {
                    return false;
                }
            }
            true
        })
        .cloned()
        .collect()
}

pub fn filter_by_length(words: &[Vec<char>], length: usize) -> Vec<Vec<char>> {
    words
        .iter()
        .filter(|word| word.len() == length)
        .cloned()
        .collect()
}

pub fn filter_by_pattern(words: &[Vec<char>], pattern: &str) -> Vec<Vec<char>> {
    let pat_chars: Vec<char> = pattern.chars().collect();
    words
        .iter()
        .filter(|word| {
            if word.len() != pat_chars.len() {
                return false;
            }
            for (wc, pc) in word.iter().zip(pat_chars.iter()) {
                if *pc != '*' && *pc != *wc {
                    return false;
                }
            }
            true
        })
        .cloned()
        .collect()
}

fn main() {
    let args: Vec<String> = std::env::args().collect();

    if args.len() < 3 {
        tp::error("At least two arguments are required", None, None);
        tp::info("Usage", "words <letters> <length> [pattern]");
        std::process::exit(1);
    }

    let allowed = args[1].chars().collect::<Vec<char>>();
    let length = match args[2].parse::<usize>() {
        Ok(n) => n,
        Err(_) => {
            tp::error("Second argument must be a number", None, None);
            tp::info("Usage", "words <letters> <length> [pattern]");
            std::process::exit(1);
        }
    };
    let pattern = if args.len() > 3 {
        Some(args[3].clone())
    } else {
        None
    };

    // let mut words = read_word_list(WORD_FILE).unwrap();
    let mut words: Vec<Vec<char>> = WORDS.lines().map(|line| line.chars().collect()).collect();

    words = filter_by_letters(&words, &allowed);
    words = filter_by_length(&words, length);
    if pattern.is_some() {
        words = filter_by_pattern(&words, &pattern.unwrap());
    }
    let word_strings: Vec<String> = words.into_iter().map(|w| w.into_iter().collect()).collect();

    tp::list(&word_strings, None);
}
