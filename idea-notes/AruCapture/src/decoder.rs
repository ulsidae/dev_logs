use anyhow::{Context, Result};
use image::{DynamicImage, ImageReader};
use std::io::Cursor;

pub fn decode_jpeg(data: &[u8]) -> Result<DynamicImage> {
    let image = ImageReader::new(Cursor::new(data))
        .with_guessed_format()
        .context("Could not identify image format")?
        .decode()
        .context("JPEG decoding failed")?;

    Ok(image)
}
