use crate::cli::backup_cmd::MAX_RESTORE_BUNDLE_BYTES;
use flate2::Compression;
use flate2::read::GzDecoder;
use flate2::write::GzEncoder;
use std::io::{Read, Write};

pub(super) fn gzip_compress(bytes: &[u8]) -> std::io::Result<Vec<u8>> {
    let mut encoder = GzEncoder::new(Vec::new(), Compression::default());
    encoder.write_all(bytes)?;
    encoder.finish()
}

pub(super) fn gzip_decompress(bytes: &[u8]) -> std::io::Result<Vec<u8>> {
    let mut decoder = GzDecoder::new(bytes).take(MAX_RESTORE_BUNDLE_BYTES + 1);
    let mut output = Vec::new();
    decoder.read_to_end(&mut output)?;
    if output.len() as u64 > MAX_RESTORE_BUNDLE_BYTES {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "decompressed backup exceeds the size limit",
        ));
    }
    Ok(output)
}
