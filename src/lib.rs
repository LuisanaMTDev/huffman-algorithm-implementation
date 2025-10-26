use clap::Parser;
use thiserror::Error;

/// CLI to compress text.
/// Implementation of huffman algorithm.
#[derive(Debug, Parser)]
#[command(version, about, long_about = None)]
pub struct Args {
    /// Text to compress.
    /// - Valid format: text
    pub text: String,

    /// Compress file.
    #[arg(short = 'f')]
    pub file: bool,
}

#[derive(Debug, Error)]
pub enum HuffError {
    #[error("This feature is not developed.")]
    UnDevelopedFeat,
}

#[derive(Debug)]
pub struct Frequency(String, i32);

pub trait Frequencies {
    fn find_frequencies(&mut self, text: &String);
    fn order_asc(&mut self);
    fn get_mut(&mut self, character: &String) -> Option<&mut i32>;
}

impl Frequencies for Vec<Frequency> {
    fn find_frequencies(&mut self, text: &String) {
        for text_char in text.chars() {
            // Get frequency, increase it if exist or push a new one
            let value_option = self.get_mut(&text_char.to_string());
            match value_option {
                Some(value) => {
                    *value += 1;
                    continue;
                },
                None => {
                    self.push(Frequency(text_char.to_string(), 1));
                    continue;
                }
            }
        }
    }

    fn order_asc(&mut self) {
        // Algorithm: Merge Sort
        // Helper: Vec<T>.remove(index: usize) to remove the first element, move the remains to the
        // left, and get the removed element (the first).
        // Visulizer of the algorithm https://www.hackerearth.com/practice/algorithms/sorting/merge-sort/visualize/
        todo!()
    }

    fn get_mut(&mut self, character: &String) -> Option<&mut i32> {
        for frequency in self {
            if frequency.0 == *character {
                return Some(&mut frequency.1);
            }
        }

        None
    }
}
