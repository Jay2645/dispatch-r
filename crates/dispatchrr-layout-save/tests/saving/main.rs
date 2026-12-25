//! Tests that save files in a pretend folder.

mod file_change;
mod folder;
// Clippy (https://github.com/rust-lang/rust-clippy) lets the helpers in
// `recover` and `save` call `unwrap` only under `#[cfg(test)]`.
#[cfg(test)]
mod recover;
#[cfg(test)]
mod save;
