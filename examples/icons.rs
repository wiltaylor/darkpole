//! Export the same crest as a multi-resolution Windows icon and a Linux PNG.
#[path = "../src/icon.rs"]
mod icon;
use image::{ExtendedColorType, ImageEncoder, codecs::png::PngEncoder};
use std::{fs, path::PathBuf};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let folder = PathBuf::from("target/package");
    fs::create_dir_all(&folder)?;
    let sizes = [16u32, 24, 32, 48, 64, 128, 256];
    let mut file = vec![0, 0, 1, 0, sizes.len() as u8, 0];
    let mut blobs = vec![];
    for size in sizes {
        let mut bytes = vec![];
        PngEncoder::new(&mut bytes).write_image(&icon::pixels(size), size, size, ExtendedColorType::Rgba8)?;
        if size == 256 {
            fs::write(folder.join("darkpole.png"), &bytes)?;
        }
        let offset = (6 + 16 * sizes.len() + blobs.len()) as u32;
        file.extend([size as u8, size as u8, 0, 0, 1, 0, 32, 0]);
        file.extend((bytes.len() as u32).to_le_bytes());
        file.extend(offset.to_le_bytes());
        blobs.extend(bytes);
    }
    file.extend(blobs);
    fs::write(folder.join("darkpole.ico"), file)?;
    Ok(())
}
