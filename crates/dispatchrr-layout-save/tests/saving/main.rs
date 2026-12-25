//! Tests that save files in a pretend folder.

mod file_change;
mod folder;
// With this line, Clippy (https://github.com/rust-lang/rust-clippy) lets the
// helpers in `save` call `unwrap`.
#[cfg(test)]
mod save;
