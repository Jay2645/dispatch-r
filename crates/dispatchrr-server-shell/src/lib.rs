//! The Dispatch-R server uses this crate to open a layout. [`last_good_copy`]
//! reads one of the layout's files. If a later read fails, it keeps the
//! contents from the last good read until the file can be read again.
//! [`layout_access`] opens the files in a layout's folders and refuses all
//! others. [`network_share`] finds out if a path leads to another computer.
//!
//! [`web_server`] sends Dispatch-R's web pages to browsers. [`entry_point`]
//! refuses requests that come from outside the local network.

// The workspace sets this too. Repeating it here keeps the rule if this crate's
// Cargo.toml stops using the workspace lints.
#![forbid(unsafe_code)]

pub mod entry_point;
pub mod last_good_copy;
pub mod layout_access;
pub mod network_share;
pub mod web_server;
