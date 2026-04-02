use anyhow::{bail, Context, Result};
use std::io::{Read, Write};

pub const MAGIC: &[u8; 3] = b"UBK";
pub const VERSION: u8 = 1;

// Size validation constants to prevent malicious or corrupted files from causing
// excessive memory allocation.
const MAX_KEY_SLOTS: usize = 4;
const MAX_WRAPPED_KEY_LEN: usize = 1024; // RSA-4096 max
const MAX_CIPHERTEXT_LEN: u64 = 100 * 1024 * 1024 * 1024; // 100GB max

// NOTE: Future version 2 of the .ubk format should use streaming authenticated
// encryption (e.g., STREAM construction or chunked AES-GCM) to avoid loading the
// entire ciphertext into memory. This would enable encrypting files larger than
// available RAM and provide better progress reporting during encryption/decryption.

#[derive(Debug, Clone, PartialEq)]
pub struct KeySlot {
    pub fingerprint: [u8; 32],
    pub wrapped_key: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct UbkHeader {
    pub key_slots: Vec<KeySlot>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct UbkFile {
    pub header: UbkHeader,
    pub nonce: [u8; 12],
    pub ciphertext: Vec<u8>,
    pub tag: [u8; 16],
}

/// Serialize the header (magic + version + key slots) into bytes suitable for use
/// as AAD in AES-GCM. This binds the header to the ciphertext so that any
/// tampering with key slots or metadata is detected during decryption.
pub fn serialize_header_for_aad(header: &UbkHeader) -> Vec<u8> {
    let mut buf = Vec::new();
    buf.extend_from_slice(MAGIC);
    buf.push(VERSION);
    buf.push(header.key_slots.len() as u8);
    for slot in &header.key_slots {
        buf.extend_from_slice(&slot.fingerprint);
        let key_len = slot.wrapped_key.len() as u32;
        buf.extend_from_slice(&key_len.to_le_bytes());
        buf.extend_from_slice(&slot.wrapped_key);
    }
    buf
}

impl UbkFile {
    pub fn write_to<W: Write>(&self, w: &mut W) -> Result<()> {
        // Magic + version
        w.write_all(MAGIC)?;
        w.write_all(&[VERSION])?;

        // Key slot count
        let slot_count = self.header.key_slots.len() as u8;
        w.write_all(&[slot_count])?;

        // Key slots
        for slot in &self.header.key_slots {
            w.write_all(&slot.fingerprint)?;
            let key_len = slot.wrapped_key.len() as u32;
            w.write_all(&key_len.to_le_bytes())?;
            w.write_all(&slot.wrapped_key)?;
        }

        // Nonce
        w.write_all(&self.nonce)?;

        // Ciphertext length + data
        let ct_len = self.ciphertext.len() as u64;
        w.write_all(&ct_len.to_le_bytes())?;
        w.write_all(&self.ciphertext)?;

        // Auth tag
        w.write_all(&self.tag)?;

        Ok(())
    }

    pub fn read_from<R: Read>(r: &mut R) -> Result<Self> {
        // Magic
        let mut magic = [0u8; 3];
        r.read_exact(&mut magic).context("failed to read magic bytes")?;
        if &magic != MAGIC {
            bail!("invalid UBK magic: expected {:?}, got {:?}", MAGIC, magic);
        }

        // Version
        let mut version = [0u8; 1];
        r.read_exact(&mut version)?;
        if version[0] != VERSION {
            bail!("unsupported UBK version: {}", version[0]);
        }

        // Key slot count
        let mut slot_count = [0u8; 1];
        r.read_exact(&mut slot_count)?;
        let slot_count = slot_count[0] as usize;

        if slot_count > MAX_KEY_SLOTS {
            bail!(
                "too many key slots: {} (maximum {})",
                slot_count,
                MAX_KEY_SLOTS
            );
        }

        // Key slots
        let mut key_slots = Vec::with_capacity(slot_count);
        for _ in 0..slot_count {
            let mut fingerprint = [0u8; 32];
            r.read_exact(&mut fingerprint)?;
            let mut key_len_bytes = [0u8; 4];
            r.read_exact(&mut key_len_bytes)?;
            let key_len = u32::from_le_bytes(key_len_bytes) as usize;

            if key_len > MAX_WRAPPED_KEY_LEN {
                bail!(
                    "wrapped key too large: {} bytes (maximum {})",
                    key_len,
                    MAX_WRAPPED_KEY_LEN
                );
            }

            let mut wrapped_key = vec![0u8; key_len];
            r.read_exact(&mut wrapped_key)?;
            key_slots.push(KeySlot { fingerprint, wrapped_key });
        }

        // Nonce
        let mut nonce = [0u8; 12];
        r.read_exact(&mut nonce)?;

        // Ciphertext
        let mut ct_len_bytes = [0u8; 8];
        r.read_exact(&mut ct_len_bytes)?;
        let ct_len = u64::from_le_bytes(ct_len_bytes);

        if ct_len > MAX_CIPHERTEXT_LEN {
            bail!(
                "ciphertext too large: {} bytes (maximum {})",
                ct_len,
                MAX_CIPHERTEXT_LEN
            );
        }

        let mut ciphertext = vec![0u8; ct_len as usize];
        r.read_exact(&mut ciphertext)?;

        // Auth tag
        let mut tag = [0u8; 16];
        r.read_exact(&mut tag)?;

        Ok(UbkFile {
            header: UbkHeader { key_slots },
            nonce,
            ciphertext,
            tag,
        })
    }
}
