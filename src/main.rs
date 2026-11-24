use crate::file_bytes::FileBytes;
use clap::{Parser, Subcommand};

#[allow(unused_imports)]
use std::env;
#[allow(unused_imports)]
use std::fs;

mod file_bytes;
mod merge;

#[derive(Parser)]
#[command(version, about = "Rust implementation of OpenAI's GPT-2 Tokenizer", long_about = None)]
struct Cli {
    /// Optional name to operate on
    name: Option<String>,

    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand)]
enum Commands {
    /// does testing things
    Bytes {
        file: String,
    },

    TopPair {
        file: String,
    },

    Merge {
        file: String,

        #[arg(long)]
        pair: String,
    },
}

fn main() {
    // You can use print statements as follows for debugging, they'll be visible when running tests.
    eprintln!("Logs from your program will appear here!");

    let cli = Cli::parse();

    match &cli.command {
        // read file as bytes
        Some(Commands::Bytes { file }) => {
            let data: Vec<u8> = fs::read(&file).unwrap();
            let file_bytes = FileBytes::from_bytes(data);
            println!("{}", serde_json::to_string(&file_bytes.bytes).unwrap());
        }

        // find most common token id pair
        Some(Commands::TopPair { file }) => {
            let data: String = fs::read_to_string(&file).unwrap();

            let (num1, num2) =
                merge::find_top_pair(&data).expect("no pair, the content might be empty.");

            println!("[{}, {}]", num1, num2)
        }

        Some(Commands::Merge { file, pair }) => {
            let pair: Vec<u32> = pair
                .split(',')
                .map(|part| {
                    part.trim()
                        .parse::<u32>()
                        .expect("pair ids must be numbers")
                })
                .collect();

            assert_eq!(pair.len(), 2, "pair must contain exactly two ids");

            let data: String = fs::read_to_string(&file).unwrap();

            let ids =
                merge::tokens_with_merge(&data, &pair).expect("updated sequence of token ids");

            println!("{}", serde_json::to_string(&ids).unwrap())
        }
        _ => {
            eprintln!("your command is not supported, or something unexpected happened.")
        }
    }
}
