use ubikeyzipper::core::encryption::{decrypt, encrypt, generate_session_key};

#[test]
fn test_encrypt_decrypt_roundtrip() {
    let key = generate_session_key();
    let plaintext = b"Secret data that must be protected".to_vec();
    let aad = b"test-aad";
    let (ciphertext, nonce, tag) = encrypt(&plaintext, &key, aad).unwrap();
    assert_ne!(ciphertext, plaintext);
    assert_eq!(nonce.len(), 12);
    assert_eq!(tag.len(), 16);
    let decrypted = decrypt(&ciphertext, &key, &nonce, &tag, aad).unwrap();
    assert_eq!(decrypted, plaintext);
}

#[test]
fn test_decrypt_wrong_key_fails() {
    let key1 = generate_session_key();
    let key2 = generate_session_key();
    let plaintext = b"Secret data".to_vec();
    let (ciphertext, nonce, tag) = encrypt(&plaintext, &key1, b"").unwrap();
    let result = decrypt(&ciphertext, &key2, &nonce, &tag, b"");
    assert!(result.is_err());
}

#[test]
fn test_decrypt_tampered_data_fails() {
    let key = generate_session_key();
    let plaintext = b"Secret data".to_vec();
    let (mut ciphertext, nonce, tag) = encrypt(&plaintext, &key, b"").unwrap();
    ciphertext[0] ^= 0xFF;
    let result = decrypt(&ciphertext, &key, &nonce, &tag, b"");
    assert!(result.is_err());
}

#[test]
fn test_session_key_is_32_bytes() {
    let key = generate_session_key();
    assert_eq!(key.len(), 32);
}

#[test]
fn test_encrypt_large_data() {
    let key = generate_session_key();
    let plaintext = vec![0x42u8; 10 * 1024 * 1024]; // 10MB
    let (ciphertext, nonce, tag) = encrypt(&plaintext, &key, b"").unwrap();
    let decrypted = decrypt(&ciphertext, &key, &nonce, &tag, b"").unwrap();
    assert_eq!(decrypted, plaintext);
}

#[test]
fn test_aad_mismatch_fails() {
    let key = generate_session_key();
    let plaintext = b"Secret data".to_vec();
    let (ciphertext, nonce, tag) = encrypt(&plaintext, &key, b"correct-aad").unwrap();
    let result = decrypt(&ciphertext, &key, &nonce, &tag, b"wrong-aad");
    assert!(result.is_err());
}

#[test]
fn test_empty_aad_roundtrip() {
    let key = generate_session_key();
    let plaintext = b"No AAD test".to_vec();
    let (ciphertext, nonce, tag) = encrypt(&plaintext, &key, b"").unwrap();
    let decrypted = decrypt(&ciphertext, &key, &nonce, &tag, b"").unwrap();
    assert_eq!(decrypted, plaintext);
}
