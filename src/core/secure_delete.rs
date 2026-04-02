use anyhow::{Context, Result};
use rand::RngCore;
use std::fs::{self, OpenOptions};
use std::io::{Seek, SeekFrom, Write};
use std::path::Path;

/// Securely delete a file by overwriting with random data, then zeros, then deleting.
pub fn secure_delete_file(path: &Path) -> Result<()> {
    let metadata = fs::metadata(path).context("failed to read file metadata")?;
    let size = metadata.len() as usize;

    // Pass 1: overwrite with random bytes
    let mut random_data = vec![0u8; size];
    rand::rng().fill_bytes(&mut random_data);
    let mut file = OpenOptions::new()
        .write(true)
        .open(path)
        .context("failed to open file for secure delete")?;
    file.write_all(&random_data).context("failed to write random data")?;
    file.sync_all()?;

    // Pass 2: overwrite with zeros
    file.seek(SeekFrom::Start(0))?;
    let zeros = vec![0u8; size];
    file.write_all(&zeros).context("failed to write zeros")?;
    file.sync_all()?;
    drop(file);

    // Pass 3: delete
    fs::remove_file(path).context("failed to remove file")?;
    Ok(())
}

/// Securely delete a folder and all its contents.
pub fn secure_delete_folder(path: &Path) -> Result<()> {
    for entry in fs::read_dir(path).context("failed to read directory")? {
        let entry = entry?;
        let file_type = entry.file_type()?;
        if file_type.is_dir() {
            secure_delete_folder(&entry.path())?;
        } else if file_type.is_file() {
            secure_delete_file(&entry.path())?;
        }
    }
    fs::remove_dir(path).context("failed to remove directory")?;
    Ok(())
}
