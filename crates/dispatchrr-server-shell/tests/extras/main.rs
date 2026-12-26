//! Tests for the files that Dispatch-R keeps in a layout's `dispatch-r` folder.
//! The names of the files come from section 7 of
//! `docs/architecture/0007-saving-changes-to-a-layout.md`.

// If a module is marked `#[cfg(test)]`, Clippy
// (https://github.com/rust-lang/rust-clippy) lets its helpers call `unwrap`.
#[cfg(test)]
mod backups;
#[cfg(test)]
mod change_log;
#[cfg(test)]
mod layout_file;
#[cfg(test)]
mod record_file;
