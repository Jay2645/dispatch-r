//! Makes a hash of a file's contents. If the contents change, the hash changes
//! too.

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

/// The SHA-256 hash of a file's contents. If two files have the same
/// fingerprint, they have the same contents. A save's note stores the hash as
/// hex.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileFingerprint(#[serde(with = "hex::serde")] [u8; 32]);

impl FileFingerprint {
    /// Makes the fingerprint of a file from its contents.
    pub fn of(contents: &[u8]) -> Self {
        Self(Sha256::digest(contents).into())
    }
}
