use anyhow::Result;
use sha1::Sha1;
use sha2::{Digest, Sha256};
use std::path::Path;

/// Compute SHA1 hash of a file
pub fn sha1_file(path: &Path) -> Result<String> {
    let data = std::fs::read(path)?;
    let mut hasher = Sha1::new();
    sha1::Digest::update(&mut hasher, &data);
    Ok(hex::encode(sha1::Digest::finalize(hasher)))
}

/// Compute SHA256 hash of a file
pub fn sha256_file(path: &Path) -> Result<String> {
    let data = std::fs::read(path)?;
    let mut hasher = Sha256::new();
    hasher.update(&data);
    Ok(hex::encode(hasher.finalize()))
}

/// Verify a file's SHA1 hash
pub fn verify_sha1(path: &Path, expected: &str) -> Result<bool> {
    let actual = sha1_file(path)?;
    Ok(actual == expected)
}

/// Verify a file's SHA256 hash
pub fn verify_sha256(path: &Path, expected: &str) -> Result<bool> {
    let actual = sha256_file(path)?;
    Ok(actual == expected)
}
