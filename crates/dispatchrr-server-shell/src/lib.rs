//! This crate has the parts of the Dispatch-R server that open files and send
//! web pages. [`last_good_copy`] keeps a copy of a file that the server reads.
//! If a later read fails, the server uses that copy. [`layout_access`] opens
//! the files in a layout's folders and refuses any file outside them.
//! [`network_share`] finds out if a path leads to another computer.
//!
//! [`prepared_answer`] sends the browser an answer that a module prepared.
//! [`web_page`] finds the file that a browser asks for. [`web_server`] sends
//! Dispatch-R's web pages to browsers. [`entry_point`] refuses requests that
//! come from outside the local network. [`install_settings`] reads the server's
//! port, its addresses, and the path of the layout's folder.

// The workspace sets this too. Repeating it here keeps the rule if this crate's
// Cargo.toml stops using the workspace lints.
#![forbid(unsafe_code)]

pub mod entry_point;
pub mod install_settings;
pub mod last_good_copy;
pub mod layout_access;
pub mod network_share;
pub mod prepared_answer;
pub mod web_page;
pub mod web_server;
