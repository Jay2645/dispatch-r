//! Draws the screens where a person finds a layout's cars and locomotives, and
//! the form that adds a car.

// The workspace sets this too. Repeating it here keeps the rule if this crate's
// Cargo.toml stops using the workspace lints.
#![forbid(unsafe_code)]

mod car_draft;
mod car_form;
mod car_problems;
mod equipment_list;
mod find;
mod find_page;
mod item_text;
mod layout_items;
mod page_buttons;
mod search_form;
mod shop;
mod type_text;

use dispatchrr_core::TextFile;

pub use car_form::{CarForm, ChangeTask};
pub use equipment_list::EquipmentList;
pub use find::Find;
pub use find_page::FindPage;
pub use layout_items::LayoutItems;
pub use shop::SHOP;

/// Sets where each part of the screens goes on the page. Each look adds its own
/// colors, font, and borders.
pub const STYLE_SHEET: &str = include_str!("equipment.css");

/// The text files of this crate.
pub const TEXT_FILES: &[TextFile] = &[
    TextFile {
        language: "en-GB",
        path: "crates/dispatchrr-inventory-screens/i18n/en-GB/dispatchrr-inventory-screens.ftl",
        text: include_str!("../i18n/en-GB/dispatchrr-inventory-screens.ftl"),
    },
    TextFile {
        language: "en-US",
        path: "crates/dispatchrr-inventory-screens/i18n/en-US/dispatchrr-inventory-screens.ftl",
        text: include_str!("../i18n/en-US/dispatchrr-inventory-screens.ftl"),
    },
];
