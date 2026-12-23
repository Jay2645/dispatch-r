//! The Dispatch-R server uses this crate to open a layout. Tell
//! [`layout_folder`] where the layout's [JMRI](https://www.jmri.org/) profile
//! is, and it finds the files that list the locations, cars, and locomotives.
//! [`last_good_copy`] reads one of those files. If a later read fails, it keeps
//! the contents from the last good read until the file can be read again.
//!
//! [`web_page`] finds the file that a browser asks for. [`web_server`] sends
//! Dispatch-R's web pages to browsers. [`entry_point`] refuses requests that
//! come from outside the local network. [`install_settings`] reads the port and
//! the addresses that the server uses.

// The workspace sets this too. Repeating it here keeps the rule if this crate's
// Cargo.toml stops using the workspace lints.
#![forbid(unsafe_code)]

pub mod entry_point;
pub mod install_settings;
pub mod last_good_copy;
pub mod layout_folder;
pub mod web_page;
pub mod web_server;
