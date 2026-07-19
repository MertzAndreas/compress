mod args;

use anyhow::{Context, Result, bail};
use args::{Cli, Commands};
use clap::Parser;

fn main() -> Result<()> {
    let cli = Cli::parse();

    let (shared_args, is_compression) = match cli.command {
        Commands::Decompress { shared } => (shared, false),
        Commands::Compress { shared } => (shared, true),
    };

    let content = std::fs::read(&shared_args.input).context("Failed to open file")?;

    if content.is_empty() {
        bail!("Input file is empty")
    }

    let result = match is_compression {
        true => compress(&content),
        false => decompress(&content),
    };

    std::fs::write(shared_args.output, result).context("Failed to write file")?;
    Ok(())
}

fn decompress(content: &Vec<u8>) -> Vec<u8> {
    content.to_vec()
}
fn compress(content: &Vec<u8>) -> Vec<u8> {
    let mut map = HashMap::new();

    for c in content {
        map.entry(*c as char).and_modify(|x| *x += 1).or_insert(1);
    }

    println!("{}", map.get(&'X').unwrap());
    println!("{}", map.get(&'t').unwrap());
    content.to_vec()
}
