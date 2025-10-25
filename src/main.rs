use std::collections::HashMap;

use anyhow::{bail, Error as AnyhowError};
use clap::Parser;
use thiserror::Error;

/// CLI to compress text.
/// Implementation of huffman algorithm.
#[derive(Debug, Parser)]
#[command(version, about, long_about = None)]
struct Args {
    /// Text to compress.
    /// - Valid format: text
    text: String,

    /// Compress file.
    #[arg(short = 'f')]
    file: bool,
}

#[derive(Debug, Error)]
enum HuffError {
    #[error("This feature is not developed.")]
    UnDevelopedFeat,
}

fn main() -> Result<(), AnyhowError> {
    let args = Args::parse();

    if args.file {
        // For now...
        bail!(HuffError::UnDevelopedFeat)
    }

    let mut map_of_frecuencies: HashMap<String, i32> = HashMap::new();

    for text_char in args.text.chars() {
    let value_option = map_of_frecuencies.get_mut(&text_char.to_string());
         match value_option {
            Some(value) => {
                // Increse the existing value in the entry with key `text_char`
                *value += 1;
                continue;
            },
            None => {
                // Create a new entrie in the hashmap
                map_of_frecuencies.insert(text_char.to_string(), 1);
                continue;
            }

        }
    }

    println!("{}", args.text);
    println!("{:?}", map_of_frecuencies);

    Ok(())
}
