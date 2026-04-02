use std::fs;
use tempfile::TempDir;
use ubikeyzipper::core::archiver;

#[test]
fn test_archive_and_extract_roundtrip() {
    let src_dir = TempDir::new().unwrap();
    let src_path = src_dir.path();
    fs::write(src_path.join("hello.txt"), "Hello, World!").unwrap();
    fs::create_dir(src_path.join("subdir")).unwrap();
    fs::write(src_path.join("subdir/nested.txt"), "Nested content").unwrap();

    let tar_bytes = archiver::archive_folder(src_path).unwrap();
    assert!(!tar_bytes.is_empty());

    let dst_dir = TempDir::new().unwrap();
    archiver::extract_tar(&tar_bytes, dst_dir.path()).unwrap();

    let hello = fs::read_to_string(dst_dir.path().join("hello.txt")).unwrap();
    assert_eq!(hello, "Hello, World!");
    let nested = fs::read_to_string(dst_dir.path().join("subdir/nested.txt")).unwrap();
    assert_eq!(nested, "Nested content");
}

#[test]
fn test_archive_empty_folder() {
    let src_dir = TempDir::new().unwrap();
    let tar_bytes = archiver::archive_folder(src_dir.path()).unwrap();
    assert!(!tar_bytes.is_empty());
}
