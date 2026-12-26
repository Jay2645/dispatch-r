//! Draws the list of cars and locomotives on the Find screen.

use dioxus::prelude::*;
use dispatchrr_equipment::InventoryItem;
use dispatchrr_web_shell::words::message;

use crate::item_text::{label_code, name, place, remarks};
use crate::type_text::model_or_type;

/// Draws one page of the list. The page is a table, and each car or locomotive
/// has a row. If there are no items, the caller shows a message instead.
#[component]
pub fn EquipmentList(items: Vec<InventoryItem>) -> Element {
    let caption = message("inventory-list")?;
    let columns = [
        message("inventory-road-number-and-model")?,
        message("inventory-label")?,
        message("inventory-kept-at")?,
        message("inventory-remarks")?,
    ];
    let rows = items.iter().map(draw_row).collect::<Result<Vec<_>, _>>()?;

    // The CSS draws each row as a card. Some screen readers then forget that
    // this is a table. The `role` attributes remind them.
    rsx! {
        table { class: "equipment-list", role: "table", tabindex: -1,
            caption { class: "hidden-text", {caption} }
            thead { class: "hidden-text", role: "rowgroup",
                tr { role: "row",
                    for column in columns {
                        th { scope: "col", role: "columnheader", {column} }
                    }
                }
            }
            tbody { role: "rowgroup", {rows.into_iter()} }
        }
    }
}

fn draw_row(item: &InventoryItem) -> Element {
    let place = place(item)?;
    let remarks = remarks(item)?;
    let model_or_type = model_or_type(item)?;
    let label = label_code(item);
    let no_label = message("inventory-no-label")?;

    rsx! {
        tr { class: "equipment", role: "row",
            th { class: "item", scope: "row", role: "rowheader",
                span { class: "plate", translate: "no", "data-value": "road-number", {name(item)} }
                span { class: "type", {model_or_type} }
            }
            td { class: "label", role: "cell",
                if let Some(label) = label {
                    span { class: "label-code", translate: "no", "data-value": "box-code", {label} }
                } else if item.needs_label_code {
                    {no_label}
                }
            }
            td { class: "place", role: "cell", "data-value": "place", {place} }
            td { class: "remarks", role: "cell",
                for remark in remarks {
                    p { {remark} }
                }
            }
        }
    }
}
