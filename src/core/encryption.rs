use aes_gcm::{
    aead::{Aead, AeadCore, KeyInit, OsRng, Payload},
    Aes256Gcm, Key, Nonce,
};
use anyhow::Result;
use zeroize::Zeroizing;

/// Generate a random 256-bit AES session key.
pub fn generate_session_key() -> Zeroizing<Vec<u8>> {
    let key = Aes256Gcm::generate_key(OsRng);
    Zeroizing::new(key.to_vec())
}

/// Encrypt plaintext with AES-256-GCM.
/// `aad` is additional authenticated data (e.g., serialized header) included in
/// the authentication tag but not encrypted.
/// Returns (ciphertext, nonce, tag).
pub fn encrypt(plaintext: &[u8], key: &[u8], aad: &[u8]) -> Result<(Vec<u8>, [u8; 12], [u8; 16])> {
    let key = Key::<Aes256Gcm>::from_slice(key);
    let cipher = Aes256Gcm::new(key);
    let nonce = Aes256Gcm::generate_nonce(&mut OsRng);

    let payload = Payload {
        msg: plaintext,
        aad,
    };

    let ciphertext_with_tag = cipher
        .encrypt(&nonce, payload)
        .map_err(|e| anyhow::anyhow!("AES-GCM encryption failed: {}", e))?;

    // aes-gcm appends the 16-byte tag to ciphertext
    let tag_start = ciphertext_with_tag.len() - 16;
    let ciphertext = ciphertext_with_tag[..tag_start].to_vec();
    let mut tag = [0u8; 16];
    tag.copy_from_slice(&ciphertext_with_tag[tag_start..]);

    let mut nonce_arr = [0u8; 12];
    nonce_arr.copy_from_slice(&nonce);

    Ok((ciphertext, nonce_arr, tag))
}

/// Decrypt ciphertext with AES-256-GCM.
/// `aad` must match the AAD used during encryption, otherwise authentication fails.
pub fn decrypt(
    ciphertext: &[u8],
    key: &[u8],
    nonce: &[u8; 12],
    tag: &[u8; 16],
    aad: &[u8],
) -> Result<Vec<u8>> {
    let key = Key::<Aes256Gcm>::from_slice(key);
    let cipher = Aes256Gcm::new(key);
    let nonce = Nonce::from_slice(nonce);

    let mut ct_with_tag = Vec::with_capacity(ciphertext.len() + 16);
    ct_with_tag.extend_from_slice(ciphertext);
    ct_with_tag.extend_from_slice(tag);

    let payload = Payload {
        msg: ct_with_tag.as_ref(),
        aad,
    };

    let plaintext = cipher
        .decrypt(nonce, payload)
        .map_err(|e| anyhow::anyhow!("AES-GCM decryption failed: {}", e))?;

    Ok(plaintext)
}
