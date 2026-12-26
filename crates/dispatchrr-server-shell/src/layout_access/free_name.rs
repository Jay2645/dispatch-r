//! Gives a file a new name. If another file already has that name, the rename
//! fails. An ordinary rename would replace that file. This module can also swap
//! two files.
//!
//! On Linux and macOS, the [rustix](https://github.com/bytecodealliance/rustix)
//! crate asks the system to rename or swap files. On Windows, the
//! [tempfile](https://github.com/Stebalien/tempfile) crate does the rename.
//! Windows cannot swap two files. The
//! [renamore](https://github.com/indianakernick/renamore) crate can also refuse
//! a name that is in use. We still need rustix for the swap, so renamore would
//! only add a crate.

#[cfg(unix)]
mod unix;
#[cfg(windows)]
mod windows;

#[cfg(unix)]
pub(super) use unix::{exchange, move_to_free_name};
#[cfg(windows)]
pub(super) use windows::{exchange, move_to_free_name};
