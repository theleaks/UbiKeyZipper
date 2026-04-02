use anyhow::{Context, Result};
use std::io::{Cursor, Read, Write};

#[derive(Debug, Clone)]
pub struct CompressionConfig {
    pub level: i32,       // 1-22
    pub num_threads: u32, // 1 to num_cpus
}

impl Default for CompressionConfig {
    fn default() -> Self {
        Self {
            level: 7,
            num_threads: num_cpus::get() as u32,
        }
    }
}

/// Compress data using zstd with multi-threading.
pub fn compress(data: &[u8], config: &CompressionConfig) -> Result<Vec<u8>> {
    let mut encoder = zstd::Encoder::new(Vec::new(), config.level)
        .context("failed to create zstd encoder")?;
    encoder.multithread(config.num_threads)
        .context("failed to set zstd threads")?;
    encoder.write_all(data)
        .context("failed to write data to zstd encoder")?;
    let compressed = encoder.finish().context("failed to finish zstd compression")?;
    Ok(compressed)
}

/// Decompress zstd data.
pub fn decompress(data: &[u8]) -> Result<Vec<u8>> {
    let mut decoder = zstd::Decoder::new(Cursor::new(data))
        .context("failed to create zstd decoder")?;
    let mut decompressed = Vec::new();
    decoder.read_to_end(&mut decompressed)
        .context("failed to decompress zstd data")?;
    Ok(decompressed)
}
