//! This crate has the parts of the Dispatch-R server that open files, send web
//! pages, and handle sign-ins. [`last_good_copy`] keeps the records from the
//! last read that worked. [`layout_access`] opens the files in a layout's
//! folders and refuses any file outside them. It writes only in the layout's
//! `dispatch-r` folder. [`layout_files`] reads and writes a layout's files
//! during a save. [`network_share`] finds out if a path leads to another
//! computer. [`extras`] reads and writes the contents of the files that
//! Dispatch-R keeps in the `dispatch-r` folder.
//!
//! [`prepared_answer`] sends the browser an answer that a module prepared.
//! [`web_page`] finds the file that a browser asks for. [`web_server`] sends
//! Dispatch-R's web pages to browsers. [`entry_point`] refuses requests that
//! come from outside the local network. [`install_settings`] reads the server's
//! port, its addresses, and the path of the layout's folder.
//!
//! [`sign_ins`] keeps the names and permissions of the people and computers
//! that may use Dispatch-R. [`password`] checks passwords.

// The workspace sets this too. Repeating it here keeps the rule if this crate's
// Cargo.toml stops using the workspace lints.
#![forbid(unsafe_code)]

pub mod entry_point;
pub mod extras;
pub mod install_settings;
pub mod last_good_copy;
pub mod layout_access;
pub mod layout_files;
pub mod network_share;
pub mod password;
pub mod prepared_answer;
pub mod sign_ins;
pub mod web_page;
pub mod web_server;
