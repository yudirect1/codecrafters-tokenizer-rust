use clap::{Parser, Subcommand};
#[allow(unused_imports)]
use std::env;
#[allow(unused_imports)]
use std::fs;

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
    Bytes { file: String },
}

fn main() {
    // You can use print statements as follows for debugging, they'll be visible when running tests.
    eprintln!("Logs from your program will appear here!");

    let cli = Cli::parse();

    // TODO: Uncomment the code below to pass the first stage
    // let args: Vec<String> = env::args().collect();
    // if args[1] == "bytes" {
    //     let data: Vec<u8> = fs::read(&args[2]).unwrap();
    //     println!("{}", serde_json::to_string(&data).unwrap());
    // } else {
    //     eprintln!("unknown command: {}", args[1]);
    // }
    //
    match &cli.command {
        Some(Commands::Bytes { file }) => {
            let data: Vec<u8> = fs::read(&file).unwrap();
            println!("{}", serde_json::to_string(&data).unwrap());
        }
        _ => {
            eprintln!("your command is not supported, or something unexpected happened.")
        }
    }
}
