use anyhow::{Context, Result};
use der::Encode;
use rsa::{pkcs1v15::Pkcs1v15Encrypt, pkcs8::DecodePublicKey, RsaPublicKey};
use sha2::{Digest, Sha256};
use yubikey::certificate::Certificate;
use yubikey::piv::{AlgorithmId, SlotId};
use yubikey::YubiKey;

const PIV_SLOT: SlotId = SlotId::KeyManagement;

/// Read the RSA public key from YubiKey's PIV Key Management slot (9d).
/// Returns (public_key, fingerprint).
pub fn read_public_key(serial: u32) -> Result<(RsaPublicKey, [u8; 32])> {
    let mut yk = YubiKey::open_by_serial(yubikey::Serial(serial))
        .map_err(|e| anyhow::anyhow!("{}", e))
        .context("failed to open YubiKey")?;

    let cert = Certificate::read(&mut yk, PIV_SLOT)
        .map_err(|e| anyhow::anyhow!("{}", e))
        .context("no certificate in PIV Key Management slot (9d)")?;

    // Get SubjectPublicKeyInfo from the certificate and encode to DER
    let spki = cert.subject_pki();
    let spki_der = spki
        .to_der()
        .map_err(|e| anyhow::anyhow!("failed to encode SPKI to DER: {}", e))?;

    // Parse the DER-encoded SPKI as an RSA public key
    let pub_key = RsaPublicKey::from_public_key_der(&spki_der)
        .context("failed to decode RSA public key from certificate")?;

    // Compute fingerprint (SHA-256 of certificate DER)
    let cert_der = cert
        .cert
        .to_der()
        .map_err(|e| anyhow::anyhow!("failed to encode certificate to DER: {}", e))?;
    let mut hasher = Sha256::new();
    hasher.update(&cert_der);
    let fingerprint: [u8; 32] = hasher.finalize().into();

    Ok((pub_key, fingerprint))
}

/// Wrap (encrypt) session key with RSA public key. Done in software.
///
// NOTE: YubiKey PIV performs raw RSA decryption. The yubikey crate handles
// PKCS#1 v1.5 unpadding internally. OAEP would require manual unpadding of
// the raw RSA output, which the yubikey crate doesn't support in v0.8.
// PKCS#1 v1.5 is acceptable here because:
// 1. The private key never leaves the hardware
// 2. An attacker cannot perform chosen-ciphertext queries against the YubiKey
//    (each attempt requires physical touch)
pub fn wrap_key(pub_key: &RsaPublicKey, session_key: &[u8]) -> Result<Vec<u8>> {
    // Use aes_gcm's re-exported OsRng which is compatible with rsa's rand_core version
    let mut rng = aes_gcm::aead::OsRng;
    let wrapped = pub_key
        .encrypt(&mut rng, Pkcs1v15Encrypt, session_key)
        .context("RSA key wrapping failed")?;
    Ok(wrapped)
}

/// Unwrap (decrypt) session key using YubiKey's PIV private key. Requires PIN + touch.
pub fn unwrap_key(serial: u32, wrapped_key: &[u8], pin: &[u8]) -> Result<Vec<u8>> {
    let mut yk = YubiKey::open_by_serial(yubikey::Serial(serial))
        .map_err(|e| anyhow::anyhow!("{}", e))
        .context("failed to open YubiKey")?;

    // Verify PIN before private key operation
    yk.verify_pin(pin)
        .map_err(|e| anyhow::anyhow!("{}", e))
        .context("PIN verification failed")?;

    let decrypted = yubikey::piv::decrypt_data(
        &mut yk,
        wrapped_key,
        AlgorithmId::Rsa2048,
        PIV_SLOT,
    )
    .map_err(|e| anyhow::anyhow!("{}", e))
    .context("PIV decrypt failed — touch your YubiKey and try again")?;

    Ok(decrypted.to_vec())
}
