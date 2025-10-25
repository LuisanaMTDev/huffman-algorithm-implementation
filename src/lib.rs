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

pub struct Frequency(String, i32);

pub trait Frequencies {
    fn find_frequencies(&mut self, text: &String);
    fn order_asc(&mut self);
}

impl Frequencies for Vec<Frequency> {
    fn find_frequencies(&mut self, text: &String) {
        todo!()
    }

    fn order_asc(&mut self) {
        todo!()
    }
}
