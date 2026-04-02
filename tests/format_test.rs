use ubikeyzipper::format::ubk::{UbkFile, UbkHeader, KeySlot, serialize_header_for_aad};

#[test]
fn test_ubk_header_roundtrip_single_key() {
    let slot = KeySlot {
        fingerprint: [0xAA; 32],
        wrapped_key: vec![0xBB; 256],
    };
    let header = UbkHeader { key_slots: vec![slot] };
    let nonce = [0xCC; 12];
    let ciphertext = vec![0xDD; 1024];
    let tag = [0xEE; 16];
    let ubk = UbkFile { header, nonce, ciphertext, tag };

    let mut buf = Vec::new();
    ubk.write_to(&mut buf).unwrap();
    let parsed = UbkFile::read_from(&mut &buf[..]).unwrap();
    assert_eq!(parsed.header.key_slots.len(), 1);
    assert_eq!(parsed.header.key_slots[0].fingerprint, [0xAA; 32]);
    assert_eq!(parsed.header.key_slots[0].wrapped_key.len(), 256);
    assert_eq!(parsed.nonce, [0xCC; 12]);
    assert_eq!(parsed.ciphertext, vec![0xDD; 1024]);
    assert_eq!(parsed.tag, [0xEE; 16]);
}

#[test]
fn test_ubk_header_roundtrip_backup_key() {
    let slot1 = KeySlot { fingerprint: [0x11; 32], wrapped_key: vec![0x22; 256] };
    let slot2 = KeySlot { fingerprint: [0x33; 32], wrapped_key: vec![0x44; 256] };
    let header = UbkHeader { key_slots: vec![slot1, slot2] };
    let ubk = UbkFile { header, nonce: [0x55; 12], ciphertext: vec![0x66; 512], tag: [0x77; 16] };

    let mut buf = Vec::new();
    ubk.write_to(&mut buf).unwrap();
    let parsed = UbkFile::read_from(&mut &buf[..]).unwrap();
    assert_eq!(parsed.header.key_slots.len(), 2);
    assert_eq!(parsed.header.key_slots[0].fingerprint, [0x11; 32]);
    assert_eq!(parsed.header.key_slots[1].fingerprint, [0x33; 32]);
}

#[test]
fn test_ubk_magic_validation() {
    let bad_data = vec![0x00; 100];
    let result = UbkFile::read_from(&mut &bad_data[..]);
    assert!(result.is_err());
}

#[test]
fn test_ubk_too_many_key_slots() {
    // Craft a binary with slot_count = 10 (exceeds MAX_KEY_SLOTS = 4)
    let mut data = Vec::new();
    data.extend_from_slice(b"UBK"); // magic
    data.push(1); // version
    data.push(10); // slot_count = 10, exceeds max
    // Don't need more data — validation should fail before reading slots
    let result = UbkFile::read_from(&mut &data[..]);
    assert!(result.is_err());
    assert!(format!("{:#}", result.unwrap_err()).contains("too many key slots"));
}

#[test]
fn test_ubk_wrapped_key_too_large() {
    // Craft a binary with one slot whose key_len exceeds MAX_WRAPPED_KEY_LEN
    let mut data = Vec::new();
    data.extend_from_slice(b"UBK"); // magic
    data.push(1); // version
    data.push(1); // slot_count = 1
    data.extend_from_slice(&[0xAA; 32]); // fingerprint
    let huge_len: u32 = 2048; // exceeds MAX_WRAPPED_KEY_LEN = 1024
    data.extend_from_slice(&huge_len.to_le_bytes());
    // Don't need actual key data — validation should fail before reading
    let result = UbkFile::read_from(&mut &data[..]);
    assert!(result.is_err());
    assert!(format!("{:#}", result.unwrap_err()).contains("wrapped key too large"));
}

#[test]
fn test_serialize_header_for_aad_deterministic() {
    let header = UbkHeader {
        key_slots: vec![KeySlot {
            fingerprint: [0xAA; 32],
            wrapped_key: vec![0xBB; 256],
        }],
    };
    let aad1 = serialize_header_for_aad(&header);
    let aad2 = serialize_header_for_aad(&header);
    assert_eq!(aad1, aad2);
    // Should start with magic + version
    assert_eq!(&aad1[..3], b"UBK");
    assert_eq!(aad1[3], 1); // version
    assert_eq!(aad1[4], 1); // slot count
}
