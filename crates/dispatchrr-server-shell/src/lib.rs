//! The Dispatch-R server uses this crate to open a layout. Tell
//! [`layout_folder`] where the layout's [JMRI](https://www.jmri.org/) profile
//! is, and it finds the files that list the locations, cars, and locomotives.

// The workspace sets this too. Repeating it here keeps the rule if this crate's
// Cargo.toml stops using the workspace lints.
#![forbid(unsafe_code)]

pub mod layout_folder;
