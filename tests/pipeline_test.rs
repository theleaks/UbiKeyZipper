use std::fs;
use tempfile::TempDir;
use ubikeyzipper::core::pipeline::{self, EncryptConfig, KeyProvider};
use anyhow::Result;

struct MockKeyProvider {
    fingerprint: [u8; 32],
}

impl MockKeyProvider {
    fn new(fp_byte: u8) -> Self {
        Self { fingerprint: [fp_byte; 32] }
    }
}

impl KeyProvider for MockKeyProvider {
    fn fingerprint(&self) -> [u8; 32] {
        self.fingerprint
    }
    fn wrap_key(&self, session_key: &[u8]) -> Result<Vec<u8>> {
        let mut wrapped = session_key.to_vec();
        for b in &mut wrapped { *b ^= 0x55; }
        Ok(wrapped)
    }
    fn unwrap_key(&self, wrapped_key: &[u8]) -> Result<Vec<u8>> {
        let mut key = wrapped_key.to_vec();
        for b in &mut key { *b ^= 0x55; }
        Ok(key)
    }
}

#[test]
fn test_full_encrypt_decrypt_pipeline() {
    let src_dir = TempDir::new().unwrap();
    fs::write(src_dir.path().join("secret.txt"), "Top secret data!").unwrap();
    fs::create_dir(src_dir.path().join("inner")).unwrap();
    fs::write(src_dir.path().join("inner/deep.txt"), "Deep secret").unwrap();

    let ubk_dir = TempDir::new().unwrap();
    let ubk_path = ubk_dir.path().join("output.ubk");

    let provider = MockKeyProvider::new(0xAA);
    let config = EncryptConfig { compression_level: 3, num_threads: 2 };

    pipeline::encrypt_folder(src_dir.path(), &ubk_path, &provider, None, &config, |_| {}).unwrap();
    assert!(ubk_path.exists());

    let dst_dir = TempDir::new().unwrap();
    pipeline::decrypt_file(&ubk_path, dst_dir.path(), &provider, 2, |_| {}).unwrap();

    assert_eq!(fs::read_to_string(dst_dir.path().join("secret.txt")).unwrap(), "Top secret data!");
    assert_eq!(fs::read_to_string(dst_dir.path().join("inner/deep.txt")).unwrap(), "Deep secret");
}

#[test]
fn test_encrypt_with_backup_key() {
    let src_dir = TempDir::new().unwrap();
    fs::write(src_dir.path().join("data.txt"), "Backup test data").unwrap();

    let ubk_dir = TempDir::new().unwrap();
    let ubk_path = ubk_dir.path().join("backup.ubk");

    let primary = MockKeyProvider::new(0xAA);
    let backup = MockKeyProvider::new(0xBB);
    let config = EncryptConfig { compression_level: 1, num_threads: 1 };

    pipeline::encrypt_folder(src_dir.path(), &ubk_path, &primary, Some(&backup), &config, |_| {}).unwrap();

    // Decrypt with backup key
    let dst_dir = TempDir::new().unwrap();
    pipeline::decrypt_file(&ubk_path, dst_dir.path(), &backup, 1, |_| {}).unwrap();
    assert_eq!(fs::read_to_string(dst_dir.path().join("data.txt")).unwrap(), "Backup test data");
}
