use clap::{Args as ClapArgs, Parser, Subcommand};
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(author, version, about = "A clean compression tool")]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand, Debug)]
pub enum Commands {
    #[command(alias = "d")]
    Decompress {
        #[command(flatten)]
        shared: SharedArgs,
    },
    #[command(alias = "c")]
    Compress {
        #[command(flatten)]
        shared: SharedArgs,
    },
}

#[derive(ClapArgs, Debug)]
pub struct SharedArgs {
    #[arg(short, long)]
    pub input: PathBuf,

    #[arg(short, long)]
    pub output: PathBuf,
}
