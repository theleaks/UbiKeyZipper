use ubikeyzipper::core::compression::{compress, decompress, CompressionConfig};

#[test]
fn test_compress_decompress_roundtrip() {
    let data = b"Hello, World! This is a test of zstd compression.".repeat(100);
    let config = CompressionConfig { level: 7, num_threads: 2 };
    let compressed = compress(&data, &config).unwrap();
    assert!(compressed.len() < data.len());
    let decompressed = decompress(&compressed).unwrap();
    assert_eq!(decompressed, data);
}

#[test]
fn test_compress_level_1_vs_22() {
    let data = b"Repeating data for compression test. ".repeat(10000);
    let fast = CompressionConfig { level: 1, num_threads: 1 };
    let slow = CompressionConfig { level: 22, num_threads: 1 };
    let fast_result = compress(&data, &fast).unwrap();
    let slow_result = compress(&data, &slow).unwrap();
    assert!(slow_result.len() <= fast_result.len());
    assert_eq!(decompress(&fast_result).unwrap(), data);
    assert_eq!(decompress(&slow_result).unwrap(), data);
}

#[test]
fn test_compress_empty_data() {
    let config = CompressionConfig { level: 3, num_threads: 1 };
    let compressed = compress(b"", &config).unwrap();
    let decompressed = decompress(&compressed).unwrap();
    assert!(decompressed.is_empty());
}

#[test]
fn test_multithread_compress() {
    let data = b"Multi-threaded compression test data. ".repeat(50000);
    let config = CompressionConfig { level: 3, num_threads: 4 };
    let compressed = compress(&data, &config).unwrap();
    let decompressed = decompress(&compressed).unwrap();
    assert_eq!(decompressed, data);
}
