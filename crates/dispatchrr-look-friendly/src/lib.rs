//! Draws Dispatch-R's screens in the Friendly look. The look has plain colors
//! and buttons that are easy to see.

// The workspace forbids unsafe code too. If this crate's Cargo.toml stops using
// the workspace lints, this line still forbids unsafe code.
#![forbid(unsafe_code)]

/// Sets the colors, the font, and the borders of the Friendly look.
pub const STYLE_SHEET: &str = include_str!("friendly.css");
