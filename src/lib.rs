use clap::ValueEnum;
use fontcull::{decompress_font, subset_font_to_woff2};
use flate2::Compression;
use flate2::write::ZlibEncoder;
use std::collections::HashSet;
use std::io::Write;

#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum OutputFormat {
    Ttf,
    Woff,
    Woff2,
}

pub fn convert_font(
    input_bytes: &[u8],
    text: Option<&str>,
    format: OutputFormat,
) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    // Collect characters
    let mut chars: HashSet<char> = HashSet::new();
    if let Some(text) = text {
        chars.extend(text.chars());
    }
    chars.insert(' ');
    chars.extend("0123456789.,!?".chars());

    match format {
        OutputFormat::Woff2 => {
            subset_font_to_woff2(input_bytes, &chars).map_err(|e| Box::new(e) as _)
        }
        OutputFormat::Ttf => {
            let woff2 = subset_font_to_woff2(input_bytes, &chars)?;
            decompress_font(&woff2).map_err(|e| Box::new(e) as _)
        }
        OutputFormat::Woff => {
            // Subset to WOFF2 first, then convert to WOFF (zlib)
            let woff2 = subset_font_to_woff2(input_bytes, &chars)?;
            let sfnt = decompress_font(&woff2)?;

            // Build WOFF header + zlib-compressed SFNT
            let mut woff = Vec::new();
            // WOFF Header (44 bytes)
            woff.extend_from_slice(b"WOFF");
            woff.extend_from_slice(&[0x00, 0x01, 0x00, 0x00]); // signature
            woff.extend_from_slice(&(sfnt.len() as u32).to_be_bytes()); // flavor (TTF)
            woff.extend_from_slice(&(sfnt.len() as u32 + 44).to_be_bytes()); // length
            woff.extend_from_slice(&[0x00, 0x01]); // num_tables
            woff.extend_from_slice(&[0x00, 0x00]); // reserved
            woff.extend_from_slice(&(sfnt.len() as u32).to_be_bytes()); // totalSfntSize
            woff.extend_from_slice(&[0x00, 0x01]); // major/minor version
            woff.extend_from_slice(&[0x00, 0x00, 0x00, 0x00]); // metaOffset
            woff.extend_from_slice(&[0x00, 0x00, 0x00, 0x00]); // metaLength
            woff.extend_from_slice(&[0x00, 0x00, 0x00, 0x00]); // metaOrigLength
            woff.extend_from_slice(&[0x00, 0x00, 0x00, 0x00]); // privOffset
            woff.extend_from_slice(&[0x00, 0x00, 0x00, 0x00]); // privLength

            // Table Directory (20 bytes)
            woff.extend_from_slice(&[0x00, 0x00, 0x00, 0x00]); // tag (ignored)
            woff.extend_from_slice(&(sfnt.len() as u32).to_be_bytes()); // offset
            let mut encoder = ZlibEncoder::new(Vec::new(), Compression::default());
            encoder.write_all(&sfnt)?;
            let compressed = encoder.finish()?;
            woff.extend_from_slice(&(compressed.len() as u32).to_be_bytes()); // compLength
            woff.extend_from_slice(&(sfnt.len() as u32).to_be_bytes()); // origLength
            woff.extend_from_slice(&[0x00, 0x00, 0x00, 0x00]); // origChecksum (skip real calc)

            // Compressed data
            woff.extend_from_slice(&compressed);

            Ok(woff)
        }
    }
}
