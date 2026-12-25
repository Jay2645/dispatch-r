//! This crate checks whether another program changed a layout's files after
//! Dispatch-R read them. It also puts a new file in place and keeps the old
//! file beside it. The types for saving several files are here. One of them is
//! for the note that a save writes before it changes anything. See
//! `docs/architecture/0007-saving-changes-to-a-layout.md` for the rules of a
//! save.
//!
//! This crate never opens a file. The caller hands over the functions that read
//! and move files.
//!
//! TODO: Save several files as one change. Before each save, check whether
//! another program changed the files. Dispatch-R cannot save a layout yet.

// The workspace sets this too. If this crate's Cargo.toml stops using the
// workspace lints, this line still applies.
#![forbid(unsafe_code)]

mod file_change;
mod file_fingerprint;
mod file_steps;
mod save_failure;
mod save_job;
mod save_note;
mod temporary_name;
mod used_path;

pub use file_change::{FileChange, Outcome};
pub use file_fingerprint::FileFingerprint;
pub use file_steps::FileSteps;
pub use save_failure::{FailureReason, LeftBehind, SaveFailure};
pub use save_job::{OldFile, SaveJob, SaveStep};
pub use save_note::{NotedFile, SaveNote};
pub use used_path::{CheckFailure, UsedPath, check_unchanged};
