//! Build-time helper: exports the original Cyanmod raster icon to PNG and multi-resolution ICO.
#[path = "../src/icon.rs"]
mod icon;

use std::{fs, io::Cursor, path::PathBuf};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let dest = PathBuf::from(
        args.get(1)
            .map(String::as_str)
            .unwrap_or("crates/app/assets/app.ico"),
    );
    let sizes = [16u32, 24, 32, 48, 64, 256];
    let mut blobs: Vec<(u32, Vec<u8>)> = Vec::new();
    for size in sizes {
        let (rgba, w, h) = icon::build_brand_rgba(size);
        let img = image::RgbaImage::from_raw(w, h, rgba).expect("icon RGBA dimensions");
        let mut data = Vec::new();
        if size == 256 {
            // PNG is the conventional encoding for the 256 px ICO frame.
            img.write_to(&mut Cursor::new(&mut data), image::ImageFormat::Png)
                .expect("encode icon PNG");
        } else {
            let mut dib = Vec::new();
            dib.extend_from_slice(&40u32.to_le_bytes());
            dib.extend_from_slice(&(size as i32).to_le_bytes());
            dib.extend_from_slice(&((size * 2) as i32).to_le_bytes()); // XOR + AND masks
            dib.extend_from_slice(&1u16.to_le_bytes()); // planes
            dib.extend_from_slice(&32u16.to_le_bytes()); // bpp
            dib.extend_from_slice(&0u32.to_le_bytes()); // BI_RGB
            dib.extend_from_slice(&0u32.to_le_bytes()); // pixel data + mask size
            dib.extend_from_slice(&0i32.to_le_bytes()); // x ppm
            dib.extend_from_slice(&0i32.to_le_bytes()); // y ppm
            dib.extend_from_slice(&0u32.to_le_bytes());
            dib.extend_from_slice(&0u32.to_le_bytes());
            for y in (0..size).rev() {
                for x in 0..size {
                    let p = img.get_pixel(x, y);
                    dib.extend_from_slice(&[p[2], p[1], p[0], p[3]]);
                }
            }
            let mask_stride = size.div_ceil(32) * 4;
            let mut mask = vec![0u8; (mask_stride * size) as usize];
            for y in 0..size {
                for x in 0..size {
                    if img.get_pixel(x, (size - 1) - y)[3] < 128 {
                        mask[(y * mask_stride + x / 8) as usize] |= 0x80 >> (x % 8);
                    }
                }
            }
            dib.extend_from_slice(&mask);
            data = dib;
        }
        blobs.push((size, data));
    }
    let mut ico = Vec::new();
    ico.extend_from_slice(&0u16.to_le_bytes());
    ico.extend_from_slice(&1u16.to_le_bytes());
    ico.extend_from_slice(&(blobs.len() as u16).to_le_bytes());
    let mut offset = 6 + 16 * blobs.len();
    for (size, data) in &blobs {
        ico.push(if *size >= 256 { 0 } else { *size as u8 });
        ico.push(if *size >= 256 { 0 } else { *size as u8 });
        ico.push(0);
        ico.push(0);
        ico.extend_from_slice(&1u16.to_le_bytes());
        ico.extend_from_slice(&32u16.to_le_bytes());
        ico.extend_from_slice(&(data.len() as u32).to_le_bytes());
        ico.extend_from_slice(&(offset as u32).to_le_bytes());
        offset += data.len();
    }
    for (_, data) in &blobs {
        ico.extend_from_slice(data);
    }
    fs::write(&dest, &ico).expect("write application icon");
    println!(
        "wrote {} frames ({} bytes) to {}",
        blobs.len(),
        ico.len(),
        dest.display()
    );
}
