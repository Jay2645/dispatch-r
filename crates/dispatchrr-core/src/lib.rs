//! The small core that Dispatch-R's modules build on.
//!
//! This crate holds only what every Dispatch-R module shares. The server, the
//! command-station drivers, and the browser front end (compiled to WebAssembly)
//! can all build on it, so the crate does no I/O and uses no async runtime or
//! UI code.
//!
//! The DCC address type is the exception. The type belongs with the other NMRA
//! DCC basics and stays here until there is a crate for those.

// Repeats the workspace's setting on purpose: the rule then holds even if this
// crate's Cargo.toml stops taking the workspace lints.
#![forbid(unsafe_code)]

pub mod address;
pub mod id;
pub mod permission;
pub mod request;
pub mod text_lookup;

pub use address::{DccAddress, DccAddressError};
pub use fluent_bundle::FluentArgs;
pub use id::{PermanentId, PermanentIdError, PermanentIdMaker};
pub use permission::{
    Allowed, EntryPoint, Need, Permission, PermissionRefusal, Permissions, Requester, Sender,
    check_permission,
};
pub use request::{RequestError, RequestFingerprint, RequestStamp};
pub use text_lookup::{MessageError, TextFile, TextFileError, TextLookup};
pub use unic_langid::LanguageIdentifier;
