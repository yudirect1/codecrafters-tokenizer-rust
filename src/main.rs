use clap::{Parser, Subcommand};
use fancy_regex;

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

    Train {
        file: String,

        #[arg(long)]
        num_merges: u32,
    },

    Encode {
        file: String,
        #[arg(long)]
        merges: Option<String>,
        #[arg(long)]
        pretokenize: Option<String>,
        #[arg(long)]
        vocab: Option<String>,
    },

    Decode {
        ids: String,
        #[arg(long)]
        merges: String,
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
            let file_bytes = file_bytes::FileBytes::from_bytes(data);
            println!("{}", serde_json::to_string(&file_bytes.bytes).unwrap());
        }

        // find most common token id pair
        Some(Commands::TopPair { file }) => {
            let data: String = fs::read_to_string(&file).unwrap();
            let data: Vec<u32> = serde_json::from_str(&data).expect("read from json");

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

        Some(Commands::Train { file, num_merges }) => {
            // recursively_merged_tokens is the final trained token vector that contains all merges
            // pairs consist of each most occurring pair of 1..num_merges
            let (_recursively_merged_tokens, pairs) =
                merge::recursive_merge(&file, *num_merges).expect("recursive merge is a training");

            println!("{}", serde_json::to_string(&pairs).unwrap());
        }

        Some(Commands::Encode {
            file,
            merges,
            pretokenize,
            vocab,
        }) => match vocab.as_deref() {
            Some(vocab_dir) => {
                let re = fancy_regex::Regex::new(r"'(?:[sdmt]|ll|ve|re)| ?\p{L}++| ?\p{N}++| ?[^\s\p{L}\p{N}]++|\s++$|\s+(?!\S)|\s").expect("new regex pattern");

                match merge::encode_with_vocab_and_merges(file, vocab_dir, re) {
                    Ok(ids) => {
                        println!("{}", serde_json::to_string(&ids).expect("ids to json"))
                    }
                    Err(err) => eprintln!("encode failed: {err}"),
                }
            }

            _ => match pretokenize.as_deref() {
                Some("gpt2") => {
                    let re = fancy_regex::Regex::new(r"'(?:[sdmt]|ll|ve|re)| ?\p{L}++| ?\p{N}++| ?[^\s\p{L}\p{N}]++|\s++$|\s+(?!\S)|\s").expect("new regex pattern");
                    if let Ok(ids) = merge::encode_with_regex(
                        file,
                        &merges.as_deref().expect("merges").to_string(),
                        re,
                    ) {
                        println!("{}", &serde_json::to_string(&ids).expect("ids to json"))
                    }
                }
                _ => {
                    if let Ok(ids) =
                        merge::encode(&file, &merges.as_deref().expect("merges").to_string())
                    {
                        println!("{:?}", &ids)
                    }
                }
            },
        },

        Some(Commands::Decode { ids, merges }) => {
            let text = merge::decode(ids, merges).expect("decoded text");

            println!("{}", serde_json::to_string(&text).unwrap())
        }

        _ => {
            eprintln!("your command is not supported, or something unexpected happened.")
        }
    }
}
