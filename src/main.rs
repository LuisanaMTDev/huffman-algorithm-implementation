use anyhow::{Error as AnyhowError, bail};
use clap::Parser;

use huff::{Args, Frequencies, Frequency, HuffError};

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
