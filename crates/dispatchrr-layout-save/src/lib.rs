//! This crate saves several files of a layout as one change. If another program
//! has changed a file, this crate leaves the file alone. If a save stopped
//! partway, call [`put_extras_back`] and then [`recover`]. If [`recover`] finds
//! no note, or reports an incomplete new file or a change by another program,
//! call [`end_save`]. If [`recover`] fails in any other way, call it again
//! before you call [`end_save`]. After you store the changes of an ended save,
//! call [`clean_up_ended_save`]. To write one file of the extras when there is
//! nothing else to save, call [`write_file`]. See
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
pub use save::{
    CleanedUp, EndedSaves, MissingFile, PutBackFailure, Recovered, RecoveryFailure,
    clean_up_ended_save, end_save, put_extras_back, recover, save, write_file,
};
pub use save_failure::{FailureReason, LeftBehind, SaveFailure};
pub use save_job::{OldFile, SaveJob, SaveStep};
pub use save_note::{NotedFile, SaveNote};
pub use used_path::{CheckFailure, UsedPath, check_unchanged};
