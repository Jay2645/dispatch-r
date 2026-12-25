//! Makes a hash of a file's contents. If the contents change, the hash changes
//! too.

use sha2::{Digest, Sha256};

/// The SHA-256 hash of a file's contents. If two files have the same
/// fingerprint, they have the same contents.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FileFingerprint([u8; 32]);

impl FileFingerprint {
    /// Makes the fingerprint of a file from its contents.
    pub fn of(contents: &[u8]) -> Self {
        Self(Sha256::digest(contents).into())
    }
}
