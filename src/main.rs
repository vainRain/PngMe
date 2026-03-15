use crate::chunk::Chunk;
use crate::chunk_type::ChunkType;
use crate::png::Png;
use clap::{Args, Parser, Subcommand};
use std::fs;
use std::path::PathBuf;
use std::str::FromStr;
mod chunk;
mod chunk_type;
mod png;

enum PngMeArgs {
    Encode(EncodeArgs),
    Decode(DecodeArgs),
    Remove(RemoveArgs),
    Print(PrintArgs),
}

#[derive(Args)]
struct EncodeArgs {
    /// Path to the input PNG file
    file_path: PathBuf,
    /// 4-character ASCII alphabetic chunk type (follows PNG chunk type rules)
    chunk_type: String,
    /// Text message to embed in the PNG file
    message: String,
    /// Optional output file path (overwrites the input file if not specified)
    #[clap(short = 'o', long = "output")]
    output: Option<PathBuf>,
}

#[derive(Args)]
struct DecodeArgs {
    /// Path to the input PNG file
    file_path: PathBuf,
    /// 4-character ASCII alphabetic chunk type to extract from the PNG file
    chunk_type: String,
}

#[derive(Args)]
struct RemoveArgs {
    /// Path to the input PNG file
    file_path: PathBuf,
    /// 4-character ASCII alphabetic chunk type to remove from the PNG file
    chunk_type: String,
}

#[derive(Args)]
struct PrintArgs {
    /// Path to the input PNG file
    file_path: PathBuf,
}

impl PngMeArgs {
    pub fn from_args() -> Self {
        let args = Cli::parse();
        match args.subcommand {
            Commands::Encode(args) => PngMeArgs::Encode(args),
            Commands::Decode(args) => PngMeArgs::Decode(args),
            Commands::Remove(args) => PngMeArgs::Remove(args),
            Commands::Print(args) => PngMeArgs::Print(args),
        }
    }
}

#[derive(Parser)]
#[command(version = "1.0.0", about = "A tool to hide/extract messages in PNG files via custom chunks", long_about = None)]
struct Cli {
    #[clap(subcommand)]
    subcommand: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Embed a text message into a PNG file as a custom chunk
    Encode(EncodeArgs),
    /// Extract a text message from a specific chunk type in a PNG file
    Decode(DecodeArgs),
    /// Remove the first occurrence of a specific chunk type from a PNG file
    Remove(RemoveArgs),
    /// Print all chunks' type in a PNG file
    Print(PrintArgs),
}

fn main() {
    let args = PngMeArgs::from_args();
    match args {
        PngMeArgs::Encode(args) => {
            let file_path = args.file_path;
            if !file_path.exists() {
                eprintln!("File dose not exist");
                return;
            }

            let buffer = fs::read(file_path.clone()).unwrap();
            let mut png = Png::try_from(buffer.as_slice()).unwrap();
            let chunk_type = ChunkType::from_str(args.chunk_type.as_str()).unwrap();
            let chunk = Chunk::new(chunk_type, args.message.into_bytes());
            png.append_chunk(chunk);
            let output_path = args.output.unwrap_or(file_path);
            fs::write(output_path, png.as_bytes()).unwrap();
            println!("Message encoded successfully.");
        }
        PngMeArgs::Decode(args) => {
            let file_path = args.file_path;
            if !file_path.exists() {
                eprintln!("File dose not exist");
                return;
            }

            let buffer = fs::read(file_path).unwrap();
            let png = Png::try_from(buffer.as_slice()).unwrap();
            if let Some(chunk) = png.chunk_by_type(args.chunk_type.as_str()) {
                println!(
                    "{}",
                    chunk
                        .data_as_string()
                        .unwrap_or("Invalid UTF-8".to_string())
                );
            } else {
                eprintln!("Chunk of type {} not found.", args.chunk_type);
            }
        }
        PngMeArgs::Remove(args) => {
            let file_path = args.file_path;
            if !file_path.exists() {
                eprintln!("File dose not exist");
                return;
            }

            let buffer = fs::read(file_path.clone()).unwrap();
            let mut png = Png::try_from(buffer.as_slice()).unwrap();
            if let Ok(_) = png.remove_first_chunk(args.chunk_type.as_str()) {
                fs::write(file_path, png.as_bytes()).unwrap();
                println!("Chunk of type {} removed successfully.", args.chunk_type);
            } else {
                eprintln!("Chunk of type {} not found.", args.chunk_type);
            }
        }
        PngMeArgs::Print(args) => {
            let file_path = args.file_path;
            if !file_path.exists() {
                eprintln!("File dose not exist");
                return;
            }

            let buffer = fs::read(file_path).unwrap();
            let png = Png::try_from(buffer.as_slice()).unwrap();
            for chunk in png.chunks() {
                println!("{}", chunk);
            }
        }
    }
}
