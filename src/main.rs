use clap::Parser;
use font_convert::{convert_font, OutputFormat};
use std::fs;
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(name = "font-convert")]
#[command(about = "Pure-Rust font subsetter → optimized WOFF2/WOFF/TTF for the web")]
#[command(version = "0.1.0")]
#[command(author = "Your Name <you@example.com>")]
struct Args {
    /// Input font file (TTF, OTF, WOFF, or WOFF2)
    #[arg(short, long)]
    input: PathBuf,

    /// Text/characters to keep in the subset (e.g. all text used on your site)
    #[arg(short, long)]
    text: String,

    /// Output file path
    #[arg(short, long, default_value = "subset.woff2")]
    output: PathBuf,

    /// Output format
    #[arg(value_enum, short = 'f', long, default_value = "woff2")]
    format: OutputFormat,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();

    // Validate input file exists
    if !args.input.exists() {
        eprintln!("Error: Input file '{}' not found", args.input.display());
        std::process::exit(1);
    }

    let input_bytes = fs::read(&args.input)?;

    let output_bytes = convert_font(&input_bytes, Some(&args.text), args.format)?;

    fs::write(&args.output, &output_bytes)?;

    println!(
        "Success! {} KB → {} KB",
        input_bytes.len() / 1024,
        output_bytes.len() / 1024
    );
    println!("Subset saved to: {}", args.output.display());

    Ok(())
}
