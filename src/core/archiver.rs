use anyhow::{Context, Result};
use std::fs;
use std::io::{Cursor, Write};
use std::path::Path;
use tar::{Archive, Builder};

/// Archive a folder into tar bytes in memory.
pub fn archive_folder(folder: &Path) -> Result<Vec<u8>> {
    let mut buf = Vec::new();
    {
        let mut builder = Builder::new(&mut buf);
        add_dir_recursive(&mut builder, folder, Path::new(""))?;
        builder.finish().context("failed to finish tar archive")?;
    }
    Ok(buf)
}

fn add_dir_recursive<W: Write>(
    builder: &mut Builder<W>,
    base: &Path,
    relative: &Path,
) -> Result<()> {
    let current = base.join(relative);
    for entry in fs::read_dir(&current).context("failed to read directory")? {
        let entry = entry?;
        let file_type = entry.file_type()?;
        let name = entry.file_name();
        let rel_path = relative.join(&name);

        if file_type.is_dir() {
            add_dir_recursive(builder, base, &rel_path)?;
        } else if file_type.is_file() {
            let full_path = base.join(&rel_path);
            builder
                .append_path_with_name(&full_path, &rel_path)
                .with_context(|| format!("failed to add file: {}", rel_path.display()))?;
        }
        // Symlinks are skipped intentionally
    }
    Ok(())
}

/// Archive folder directly into a zstd-compressed stream (streaming, lower memory).
pub fn archive_folder_compressed(folder: &Path, level: i32, num_threads: u32) -> Result<Vec<u8>> {
    let mut encoder =
        zstd::Encoder::new(Vec::new(), level).context("failed to create zstd encoder")?;
    encoder
        .multithread(num_threads)
        .context("failed to set zstd threads")?;

    {
        let mut builder = Builder::new(&mut encoder);
        add_dir_recursive(&mut builder, folder, Path::new(""))?;
        builder.finish().context("failed to finish tar archive")?;
    }

    let compressed = encoder.finish().context("failed to finish zstd compression")?;
    Ok(compressed)
}

/// Archive a single file into a compressed stream.
pub fn archive_file_compressed(file_path: &Path, level: i32, num_threads: u32) -> Result<Vec<u8>> {
    let mut encoder =
        zstd::Encoder::new(Vec::new(), level).context("failed to create zstd encoder")?;
    encoder
        .multithread(num_threads)
        .context("failed to set zstd threads")?;

    {
        let mut builder = Builder::new(&mut encoder);
        let file_name = file_path
            .file_name()
            .context("file has no name")?;
        builder
            .append_path_with_name(file_path, file_name)
            .context("failed to add file to archive")?;
        builder.finish().context("failed to finish tar archive")?;
    }

    let compressed = encoder.finish().context("failed to finish zstd compression")?;
    Ok(compressed)
}

/// Extract tar bytes to a destination folder.
pub fn extract_tar(tar_bytes: &[u8], dest: &Path) -> Result<()> {
    let cursor = Cursor::new(tar_bytes);
    let mut archive = Archive::new(cursor);
    archive
        .unpack(dest)
        .context("failed to extract tar archive")?;
    Ok(())
}

/// Extract from zstd-compressed tar data directly (streaming, lower memory).
pub fn extract_compressed_tar(compressed: &[u8], dest: &Path) -> Result<()> {
    let decoder =
        zstd::Decoder::new(Cursor::new(compressed)).context("failed to create zstd decoder")?;
    let mut archive = Archive::new(decoder);
    archive
        .unpack(dest)
        .context("failed to extract tar archive")?;
    Ok(())
}
