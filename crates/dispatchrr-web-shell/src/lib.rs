//! Draws the frame around every screen in Dispatch-R's web page.

// The workspace sets this too. Repeating it here keeps the rule if this crate's
// Cargo.toml stops using the workspace lints.
#![forbid(unsafe_code)]

mod bottom_bar;
pub mod browser;
pub mod frame;
mod home;
mod icons;
mod popup;
pub mod settings;
pub mod views;
pub mod words;

pub use home::show_home;
