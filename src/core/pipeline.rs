use crate::core::archiver;
use crate::core::compression::{self, CompressionConfig};
use crate::core::encryption;
use crate::format::ubk::{self, KeySlot, UbkFile, UbkHeader};
use anyhow::{Context, Result};
use std::fs::File;
use std::io::{BufReader, BufWriter};
use std::path::Path;
use zeroize::{Zeroize, Zeroizing};

#[derive(Debug, Clone)]
pub struct Progress {
    pub stage: &'static str,
    pub percent: f32,
}

#[derive(Debug, Clone)]
pub struct EncryptConfig {
    pub compression_level: i32,
    pub num_threads: u32,
}

/// Trait for key wrapping/unwrapping — allows mocking YubiKey in tests.
pub trait KeyProvider {
    fn fingerprint(&self) -> [u8; 32];
    fn wrap_key(&self, session_key: &[u8]) -> Result<Vec<u8>>;
    fn unwrap_key(&self, wrapped_key: &[u8]) -> Result<Vec<u8>>;
}

/// Encrypt a folder: tar -> zstd -> AES-256-GCM -> .ubk file.
pub fn encrypt_folder<F: Fn(Progress)>(
    folder: &Path,
    output: &Path,
    primary_key: &dyn KeyProvider,
    backup_key: Option<&dyn KeyProvider>,
    config: &EncryptConfig,
    on_progress: F,
) -> Result<()> {
    on_progress(Progress { stage: "Archiving", percent: 0.0 });
    let mut tar_data = archiver::archive_folder(folder).context("failed to archive folder")?;
    on_progress(Progress { stage: "Archiving", percent: 1.0 });

    on_progress(Progress { stage: "Compressing", percent: 0.0 });
    let comp_config = CompressionConfig {
        level: config.compression_level,
        num_threads: config.num_threads,
    };
    let mut compressed = compression::compress(&tar_data, &comp_config).context("compression failed")?;
    // Zeroize tar data — it contains the plaintext files
    tar_data.zeroize();
    drop(tar_data);
    on_progress(Progress { stage: "Compressing", percent: 1.0 });

    on_progress(Progress { stage: "Wrapping key (touch YubiKey)", percent: 0.0 });
    let session_key: Zeroizing<Vec<u8>> = encryption::generate_session_key();

    let wrapped_primary = primary_key.wrap_key(&session_key).context("primary key wrapping failed")?;
    let primary_slot = KeySlot {
        fingerprint: primary_key.fingerprint(),
        wrapped_key: wrapped_primary,
    };

    let mut key_slots = vec![primary_slot];

    if let Some(backup) = backup_key {
        let wrapped_backup = backup.wrap_key(&session_key).context("backup key wrapping failed")?;
        key_slots.push(KeySlot {
            fingerprint: backup.fingerprint(),
            wrapped_key: wrapped_backup,
        });
    }
    on_progress(Progress { stage: "Wrapping key", percent: 1.0 });

    on_progress(Progress { stage: "Encrypting", percent: 0.0 });

    // Build header and serialize for AAD so that header tampering is detected
    let header = UbkHeader { key_slots };
    let aad = ubk::serialize_header_for_aad(&header);

    let (ciphertext, nonce, tag) = encryption::encrypt(&compressed, &session_key, &aad)
        .context("encryption failed")?;
    // Zeroize compressed data
    compressed.zeroize();
    drop(compressed);
    // session_key is automatically zeroized when Zeroizing<Vec<u8>> drops
    on_progress(Progress { stage: "Encrypting", percent: 1.0 });

    on_progress(Progress { stage: "Writing file", percent: 0.0 });
    let ubk = UbkFile {
        header,
        nonce,
        ciphertext,
        tag,
    };

    let file = File::create(output).with_context(|| format!("failed to create: {}", output.display()))?;
    let mut writer = BufWriter::new(file);
    ubk.write_to(&mut writer)?;

    on_progress(Progress { stage: "Done", percent: 1.0 });
    Ok(())
}

/// Decrypt a .ubk file: read -> AES-256-GCM decrypt -> zstd decompress -> tar extract.
pub fn decrypt_file<F: Fn(Progress)>(
    ubk_path: &Path,
    output_dir: &Path,
    key_provider: &dyn KeyProvider,
    on_progress: F,
) -> Result<()> {
    on_progress(Progress { stage: "Reading file", percent: 0.0 });
    let file = File::open(ubk_path).with_context(|| format!("failed to open: {}", ubk_path.display()))?;
    let mut reader = BufReader::new(file);
    let ubk = UbkFile::read_from(&mut reader).context("failed to parse .ubk file")?;
    on_progress(Progress { stage: "Reading file", percent: 1.0 });

    let my_fingerprint = key_provider.fingerprint();
    let slot = ubk.header.key_slots.iter()
        .find(|s| s.fingerprint == my_fingerprint)
        .context("no matching key slot — this YubiKey cannot decrypt this file")?;

    on_progress(Progress { stage: "Unwrapping key (touch YubiKey)", percent: 0.0 });
    let session_key = Zeroizing::new(
        key_provider.unwrap_key(&slot.wrapped_key).context("key unwrapping failed")?
    );
    on_progress(Progress { stage: "Unwrapping key", percent: 1.0 });

    on_progress(Progress { stage: "Decrypting", percent: 0.0 });
    // Recompute AAD from the header to verify integrity
    let aad = ubk::serialize_header_for_aad(&ubk.header);
    let mut compressed = encryption::decrypt(&ubk.ciphertext, &session_key, &ubk.nonce, &ubk.tag, &aad)
        .context("decryption failed")?;
    // session_key is automatically zeroized when Zeroizing<Vec<u8>> drops
    on_progress(Progress { stage: "Decrypting", percent: 1.0 });

    on_progress(Progress { stage: "Decompressing", percent: 0.0 });
    let tar_data = compression::decompress(&compressed).context("decompression failed")?;
    // Zeroize compressed plaintext
    compressed.zeroize();
    drop(compressed);
    on_progress(Progress { stage: "Decompressing", percent: 1.0 });

    on_progress(Progress { stage: "Extracting", percent: 0.0 });
    archiver::extract_tar(&tar_data, output_dir).context("extraction failed")?;
    on_progress(Progress { stage: "Done", percent: 1.0 });

    Ok(())
}
