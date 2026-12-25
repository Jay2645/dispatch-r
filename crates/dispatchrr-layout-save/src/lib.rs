//! This crate saves several files of a layout as one change. If another program
//! has changed a file, this crate leaves the file alone. If a save stopped
//! partway, call [`recover`]. See
//! `docs/architecture/0007-saving-changes-to-a-layout.md` for the rules of a
//! save.
//!
//! This crate never opens a file. The caller hands over the functions that read
//! and write files.

// The workspace sets this too. If this crate's Cargo.toml stops using the
// workspace lints, this line still applies.
#![forbid(unsafe_code)]

mod file_change;
mod file_fingerprint;
mod file_steps;
mod save;
mod save_failure;
mod save_job;
mod save_note;
mod temporary_name;
mod used_path;

pub use file_change::{FileChange, Outcome};
pub use file_fingerprint::FileFingerprint;
pub use file_steps::FileSteps;
pub use save::{Recovered, RecoveryFailure, recover, save};
pub use save_failure::{FailureReason, LeftBehind, SaveFailure};
pub use save_job::{OldFile, SaveJob, SaveStep};
pub use save_note::{NotedFile, SaveNote};
pub use used_path::{CheckFailure, UsedPath, check_unchanged};
