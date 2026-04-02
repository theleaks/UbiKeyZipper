use anyhow::{Context, Result};
use std::fs;
use std::io::Cursor;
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

fn add_dir_recursive(builder: &mut Builder<&mut Vec<u8>>, base: &Path, relative: &Path) -> Result<()> {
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
    }
    Ok(())
}

/// Extract tar bytes to a destination folder.
pub fn extract_tar(tar_bytes: &[u8], dest: &Path) -> Result<()> {
    let cursor = Cursor::new(tar_bytes);
    let mut archive = Archive::new(cursor);
    archive.unpack(dest).context("failed to extract tar archive")?;
    Ok(())
}
