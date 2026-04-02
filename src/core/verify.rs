use crate::format::ubk::UbkFile;
use anyhow::{Context, Result};
use std::fs::File;
use std::io::BufReader;
use std::path::Path;

fn to_hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{:02x}", b)).collect()
}

#[derive(Debug)]
pub struct VerifyResult {
    pub valid_format: bool,
    pub version: u8,
    pub key_slot_count: usize,
    pub fingerprints: Vec<String>,
    pub ciphertext_size: usize,
}

/// Verify a .ubk file's integrity without decrypting.
/// Checks format, version, header structure.
pub fn verify_ubk(path: &Path) -> Result<VerifyResult> {
    let file =
        File::open(path).with_context(|| format!("failed to open: {}", path.display()))?;
    let mut reader = BufReader::new(file);
    let ubk = UbkFile::read_from(&mut reader).context("invalid .ubk file")?;

    let fingerprints = ubk
        .header
        .key_slots
        .iter()
        .map(|slot| to_hex(&slot.fingerprint))
        .collect();

    Ok(VerifyResult {
        valid_format: true,
        version: 1,
        key_slot_count: ubk.header.key_slots.len(),
        fingerprints,
        ciphertext_size: ubk.ciphertext.len(),
    })
}
