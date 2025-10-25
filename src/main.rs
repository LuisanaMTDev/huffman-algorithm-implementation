use anyhow::{bail, Error as AnyhowError};
use clap::Parser;

use huff::{Args, Frequency, HuffError, Frequencies};

fn main() -> Result<(), AnyhowError> {
    let args = Args::parse();
    let mut frequencies: Vec<Frequency> = vec![];

    if args.file {
        // For now...
        bail!(HuffError::UnDevelopedFeat)
    } else {
        // Huffman compression for raw text
        frequencies.find_frequencies(&args.text);
        frequencies.order_asc();

        println!("{}", args.text);
        println!("{:?}", frequencies);
    }

    Ok(())
}
