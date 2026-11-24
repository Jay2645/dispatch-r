//! Core domain model for Dispatch-R.
//!
//! This crate is deliberately free of I/O, async runtimes, and UI code so it
//! can be used by the server, the command-station drivers, and (compiled to
//! WebAssembly) the browser front end alike.

#![forbid(unsafe_code)]

pub mod address;

pub use address::{DccAddress, DccAddressError};
