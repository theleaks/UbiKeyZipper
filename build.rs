use std::fs;
use std::io::Write;
use std::path::Path;

fn main() {
    // Generate icon if it doesn't exist
    let icon_path = Path::new("assets/icon.ico");
    if !icon_path.exists() {
        fs::create_dir_all("assets").ok();
        generate_simple_ico(icon_path);
    }

    #[cfg(target_os = "windows")]
    {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/icon.ico");
        res.compile().expect("Failed to compile Windows resources");
    }
}

fn generate_simple_ico(path: &Path) {
    // Generate a 32x32 RGBA icon with a blue/dark gradient shield-like look
    let size: u32 = 32;
    let mut pixels = Vec::new();

    for y in 0..size {
        for x in 0..size {
            let cx = (x as f32 - 15.5) / 15.5;
            let cy = (y as f32 - 15.5) / 15.5;
            let dist = (cx * cx + cy * cy).sqrt();

            if dist < 0.85 {
                // Inside circle - blue gradient
                let r = (40.0 + 30.0 * (1.0 - dist)) as u8;
                let g = (80.0 + 50.0 * (1.0 - dist)) as u8;
                let b = (180.0 + 50.0 * (1.0 - dist)) as u8;
                let a = 255u8;
                pixels.extend_from_slice(&[b, g, r, a]); // BGRA for ICO
            } else if dist < 0.95 {
                // Border ring - bright blue
                pixels.extend_from_slice(&[230, 130, 70, 255u8]); // BGRA
            } else {
                // Outside - transparent
                pixels.extend_from_slice(&[0, 0, 0, 0]);
            }
        }
    }

    // ICO file format
    let mut ico = Vec::new();
    // ICONDIR header
    ico.extend_from_slice(&0u16.to_le_bytes()); // reserved
    ico.extend_from_slice(&1u16.to_le_bytes()); // type = ICO
    ico.extend_from_slice(&1u16.to_le_bytes()); // count = 1

    // ICONDIRENTRY
    let bmp_size = 40 + (size * size * 4); // BITMAPINFOHEADER + pixel data
    ico.push(size as u8); // width
    ico.push(size as u8); // height
    ico.push(0); // color palette
    ico.push(0); // reserved
    ico.extend_from_slice(&1u16.to_le_bytes()); // color planes
    ico.extend_from_slice(&32u16.to_le_bytes()); // bits per pixel
    ico.extend_from_slice(&bmp_size.to_le_bytes()); // size of image data
    ico.extend_from_slice(&22u32.to_le_bytes()); // offset to image data (6 + 16 = 22)

    // BITMAPINFOHEADER
    ico.extend_from_slice(&40u32.to_le_bytes()); // header size
    ico.extend_from_slice(&(size as i32).to_le_bytes()); // width
    ico.extend_from_slice(&((size * 2) as i32).to_le_bytes()); // height (doubled for ICO)
    ico.extend_from_slice(&1u16.to_le_bytes()); // planes
    ico.extend_from_slice(&32u16.to_le_bytes()); // bpp
    ico.extend_from_slice(&0u32.to_le_bytes()); // compression
    ico.extend_from_slice(&0u32.to_le_bytes()); // image size (0 for uncompressed)
    ico.extend_from_slice(&0i32.to_le_bytes()); // x ppm
    ico.extend_from_slice(&0i32.to_le_bytes()); // y ppm
    ico.extend_from_slice(&0u32.to_le_bytes()); // colors used
    ico.extend_from_slice(&0u32.to_le_bytes()); // colors important

    // Pixel data (bottom-up for BMP)
    for y in (0..size).rev() {
        let row_start = (y * size * 4) as usize;
        let row_end = row_start + (size * 4) as usize;
        ico.extend_from_slice(&pixels[row_start..row_end]);
    }

    let mut f = fs::File::create(path).expect("Failed to create icon");
    f.write_all(&ico).expect("Failed to write icon");
}
