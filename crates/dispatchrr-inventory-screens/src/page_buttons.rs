//! Draws the page number of a list and the buttons that open another page.

use dioxus::prelude::*;
use dispatchrr_core::FluentArgs;
use dispatchrr_inventory::ITEMS_PER_PAGE;
use dispatchrr_web_shell::words::{message, message_with};

/// If a list has more than one page, this function draws the page number and
/// the page buttons. The first page has no `Previous` button, and the last page
/// has no `Next` button.
#[component]
pub(crate) fn PageButtons(page: usize, total: usize, on_page: EventHandler<usize>) -> Element {
    let is_last = page.saturating_mul(ITEMS_PER_PAGE) >= total;

    if page <= 1 && is_last {
        return rsx! {};
    }

    let mut args = FluentArgs::new();
    args.set("page", page);
    let number = message_with("inventory-page", &args)?;
    let pages = message("inventory-pages")?;

    rsx! {
        nav { class: "pages", aria_label: pages,
            if page > 1 {
                PageButton {
                    id: "previous-page",
                    text: message("inventory-previous")?,
                    name: message("inventory-previous-page")?,
                    on_click: move |()| on_page.call(page.saturating_sub(1)),
                }
            }
            span { role: "status", "data-announce": "", {number} }

            if !is_last {
                PageButton {
                    id: "next-page",
                    text: message("inventory-next")?,
                    name: message("inventory-next-page")?,
                    on_click: move |()| on_page.call(page.saturating_add(1)),
                }
            }
        }
    }
}

// `text` has an arrow in it. A screen reader announces `name` in place of
// `text`.
#[component]
fn PageButton(id: &'static str, text: String, name: String, on_click: EventHandler) -> Element {
    rsx! {
        button {
            r#type: "button",
            class: "page-button",
            aria_label: name,
            "data-component": "page-button",
            "data-control": id,
            "data-announces": "",
            onclick: move |_| on_click.call(()),
            {text}
        }
    }
}
