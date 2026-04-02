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

// Encrypt stage weights (must sum to 1.0)
const ENC_ARCHIVE: f32 = 0.10;
const ENC_COMPRESS: f32 = 0.40;
const ENC_WRAP: f32 = 0.05;
const ENC_ENCRYPT: f32 = 0.35;
const ENC_WRITE: f32 = 0.10;

// Decrypt stage weights (must sum to 1.0)
const DEC_READ: f32 = 0.10;
const DEC_UNWRAP: f32 = 0.05;
const DEC_DECRYPT: f32 = 0.35;
const DEC_DECOMPRESS: f32 = 0.40;
const DEC_EXTRACT: f32 = 0.10;

fn stage_progress(stage: &'static str, stage_start: f32, stage_weight: f32, inner: f32) -> Progress {
    Progress {
        stage,
        percent: stage_start + stage_weight * inner.clamp(0.0, 1.0),
    }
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
    // Stage 1: Archive
    on_progress(stage_progress("Archiving...", 0.0, ENC_ARCHIVE, 0.0));
    let mut tar_data = archiver::archive_folder(folder).context("failed to archive folder")?;
    on_progress(stage_progress("Archiving...", 0.0, ENC_ARCHIVE, 1.0));

    // Stage 2: Compress
    let base = ENC_ARCHIVE;
    on_progress(stage_progress("Compressing...", base, ENC_COMPRESS, 0.0));
    let comp_config = CompressionConfig {
        level: config.compression_level,
        num_threads: config.num_threads,
    };
    let mut compressed = compression::compress(&tar_data, &comp_config).context("compression failed")?;
    tar_data.zeroize();
    drop(tar_data);
    on_progress(stage_progress("Compressing...", base, ENC_COMPRESS, 1.0));

    // Stage 3: Wrap key
    let base = ENC_ARCHIVE + ENC_COMPRESS;
    on_progress(stage_progress("Wrapping key (touch YubiKey)...", base, ENC_WRAP, 0.0));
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
    on_progress(stage_progress("Wrapping key...", base, ENC_WRAP, 1.0));

    // Stage 4: Encrypt
    let base = ENC_ARCHIVE + ENC_COMPRESS + ENC_WRAP;
    on_progress(stage_progress("Encrypting...", base, ENC_ENCRYPT, 0.0));

    let header = UbkHeader { key_slots };
    let aad = ubk::serialize_header_for_aad(&header);

    let (ciphertext, nonce, tag) = encryption::encrypt(&compressed, &session_key, &aad)
        .context("encryption failed")?;
    compressed.zeroize();
    drop(compressed);
    on_progress(stage_progress("Encrypting...", base, ENC_ENCRYPT, 1.0));

    // Stage 5: Write file
    let base = ENC_ARCHIVE + ENC_COMPRESS + ENC_WRAP + ENC_ENCRYPT;
    on_progress(stage_progress("Writing file...", base, ENC_WRITE, 0.0));
    let ubk = UbkFile {
        header,
        nonce,
        ciphertext,
        tag,
    };

    let file = File::create(output).with_context(|| format!("failed to create: {}", output.display()))?;
    let mut writer = BufWriter::new(file);
    ubk.write_to(&mut writer)?;

    on_progress(Progress { stage: "Done!", percent: 1.0 });
    Ok(())
}

/// Decrypt a .ubk file: read -> AES-256-GCM decrypt -> zstd decompress -> tar extract.
pub fn decrypt_file<F: Fn(Progress)>(
    ubk_path: &Path,
    output_dir: &Path,
    key_provider: &dyn KeyProvider,
    _num_threads: u32,
    on_progress: F,
) -> Result<()> {
    // Stage 1: Read file
    on_progress(stage_progress("Reading file...", 0.0, DEC_READ, 0.0));
    let file = File::open(ubk_path).with_context(|| format!("failed to open: {}", ubk_path.display()))?;
    let mut reader = BufReader::new(file);
    let ubk = UbkFile::read_from(&mut reader).context("failed to parse .ubk file")?;
    on_progress(stage_progress("Reading file...", 0.0, DEC_READ, 1.0));

    let my_fingerprint = key_provider.fingerprint();
    let slot = ubk.header.key_slots.iter()
        .find(|s| s.fingerprint == my_fingerprint)
        .context("no matching key slot — this YubiKey cannot decrypt this file")?;

    // Stage 2: Unwrap key
    let base = DEC_READ;
    on_progress(stage_progress("Unwrapping key (touch YubiKey)...", base, DEC_UNWRAP, 0.0));
    let session_key = Zeroizing::new(
        key_provider.unwrap_key(&slot.wrapped_key).context("key unwrapping failed")?
    );
    on_progress(stage_progress("Unwrapping key...", base, DEC_UNWRAP, 1.0));

    // Stage 3: Decrypt
    let base = DEC_READ + DEC_UNWRAP;
    on_progress(stage_progress("Decrypting...", base, DEC_DECRYPT, 0.0));
    let aad = ubk::serialize_header_for_aad(&ubk.header);
    let mut compressed = encryption::decrypt(&ubk.ciphertext, &session_key, &ubk.nonce, &ubk.tag, &aad)
        .context("decryption failed")?;
    on_progress(stage_progress("Decrypting...", base, DEC_DECRYPT, 1.0));

    // Stage 4: Decompress
    let base = DEC_READ + DEC_UNWRAP + DEC_DECRYPT;
    on_progress(stage_progress("Decompressing...", base, DEC_DECOMPRESS, 0.0));
    let tar_data = compression::decompress(&compressed).context("decompression failed")?;
    compressed.zeroize();
    drop(compressed);
    on_progress(stage_progress("Decompressing...", base, DEC_DECOMPRESS, 1.0));

    // Stage 5: Extract
    let base = DEC_READ + DEC_UNWRAP + DEC_DECRYPT + DEC_DECOMPRESS;
    on_progress(stage_progress("Extracting...", base, DEC_EXTRACT, 0.0));
    archiver::extract_tar(&tar_data, output_dir).context("extraction failed")?;

    on_progress(Progress { stage: "Done!", percent: 1.0 });
    Ok(())
}
