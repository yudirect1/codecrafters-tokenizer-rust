use crate::file_bytes::FileBytes;
use clap::{Parser, Subcommand};

#[allow(unused_imports)]
use std::env;
#[allow(unused_imports)]
use std::fs;

mod file_bytes;
mod top_pair;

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
                top_pair::find_top_pair(&data).expect("no pair, the content might be empty.");

            println!("[{}, {}]", num1, num2)
        }
        _ => {
            eprintln!("your command is not supported, or something unexpected happened.")
        }
    }
}
