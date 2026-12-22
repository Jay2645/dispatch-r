//! Dispatch-R's server shell, the only part that opens a layout's folder.
//! [`layout_folder`] finds the layout's files.

// The workspace sets this too. Repeating it here keeps the rule if this crate's
// Cargo.toml stops using the workspace lints.
#![forbid(unsafe_code)]

pub mod layout_folder;
