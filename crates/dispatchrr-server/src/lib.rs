//! This crate is the Dispatch-R server program. It reads the files of a
//! [JMRI](https://www.jmri.org/) layout and lists the layout's cars and
//! locomotives.

// The workspace sets this too. Repeating it here keeps the rule if this crate's
// Cargo.toml stops using the workspace lints.
#![forbid(unsafe_code)]

pub mod open_layout;
