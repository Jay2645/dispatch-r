//! Saves files in a made-up layout on a real disk.

// If a module is marked `#[cfg(test)]`, Clippy
// (https://github.com/rust-lang/rust-clippy) lets its helpers call `unwrap`.
#[cfg(test)]
mod layout;
#[cfg(test)]
mod save;
#[cfg(test)]
mod steps;
