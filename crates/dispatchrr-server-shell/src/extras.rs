//! The files that Dispatch-R keeps in a layout's `dispatch-r` folder. See
//! section 7 of `docs/architecture/0007-saving-changes-to-a-layout.md` for the
//! list. The caller opens each file and passes its contents to these modules.
//!
//! TODO: add a module for the files in `records/`. They hold the facts that
//! only Dispatch-R keeps, such as the price of a car.

pub mod change_log;
pub mod layout_file;
