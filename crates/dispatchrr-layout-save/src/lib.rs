//! This crate checks whether another program changed a layout's files after
//! Dispatch-R read them. See
//! `docs/architecture/0007-saving-changes-to-a-layout.md` for the rules of a
//! save.
//!
//! This crate never opens a file. The caller hands over a function that reads a
//! file and a function that lists a folder.
//!
//! TODO: Call this check before each save. Dispatch-R cannot save a layout yet.

// The workspace sets this too. If this crate's Cargo.toml stops using the
// workspace lints, this line still applies.
#![forbid(unsafe_code)]

mod file_fingerprint;
mod used_path;

pub use file_fingerprint::FileFingerprint;
pub use used_path::{CheckFailure, UsedPath, check_unchanged};
