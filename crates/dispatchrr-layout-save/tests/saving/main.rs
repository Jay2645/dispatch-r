//! Tests that save files in a pretend folder.

mod file_change;
mod folder;
// If a module is marked `#[cfg(test)]`, Clippy
// (https://github.com/rust-lang/rust-clippy) lets its helpers call `unwrap`.
#[cfg(test)]
mod clean_up;
#[cfg(test)]
mod end_save;
#[cfg(test)]
mod missing_files;
#[cfg(test)]
mod recover;
#[cfg(test)]
mod save;
#[cfg(test)]
mod write_file;
