//! The small core that Dispatch-R's modules build on.
//!
//! This crate has no I/O, async runtimes or UI code, so the server, the
//! command-station drivers and the browser front end (compiled to WebAssembly)
//! can all use it. It holds only what all of Dispatch-R's modules share.
//!
//! The DCC address type is the exception. It belongs with the other NMRA DCC
//! basics, and it stays here only until there is a crate for those.

// Repeats the workspace's setting on purpose: the rule then holds even if this
// crate's Cargo.toml stops taking the workspace lints.
#![forbid(unsafe_code)]

pub mod address;

pub use address::{DccAddress, DccAddressError};
