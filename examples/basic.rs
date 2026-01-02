use font_convert::{convert_font, OutputFormat};
use std::fs;
use std::path::PathBuf;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut font_path = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    font_path.push("NotoSans-Regular.ttf");

    let input = fs::read(&font_path)?;

    let text = "Hello World! café 🦀 123 ABCdefghijklmnopqrstuvwxyz.,!?";

    let output = convert_font(&input, Some(text), OutputFormat::Woff2)?;

    let mut output_path = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    output_path.push("examples/noto-subset.woff2");
    fs::write(&output_path, &output)?;

    println!(
        "Success! Original: {} KB → Subset WOFF2: {} KB",
        input.len() / 1024,
        output.len() / 1024
    );
    println!("Saved to {}", output_path.display());

    Ok(())
}
