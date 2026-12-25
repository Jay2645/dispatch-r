//! Draws the search box and the Still to label button.

use dioxus::prelude::*;
use dispatchrr_core::FluentArgs;
use dispatchrr_web_shell::words::{message, message_with};

/// Draws the search box and the Still to label button. If any item needs a
/// label or the button starts out on, the screen shows the button. After a
/// person presses the button, the screen keeps showing it.
#[component]
pub(crate) fn SearchForm(
    text: String,
    only_unlabeled: bool,
    still_to_label: usize,
    on_type: EventHandler<String>,
    on_switch: EventHandler<bool>,
) -> Element {
    let heading = message("inventory-find")?;
    let hint = message("inventory-find-hint")?;
    let mut args = FluentArgs::new();
    args.set("count", still_to_label);
    let button = message_with("inventory-still-to-label", &args)?;

    // If a person switches the button off, the button stays on the screen. If
    // it went away, the keyboard focus would jump to the top of the page.
    let mut was_used = use_signal(|| false);

    rsx! {
        h1 { class: "hidden-text",
            label { r#for: "find", {heading} }
        }
        div { role: "search", class: "search-form",
            input {
                id: "find",
                class: "search-box",
                r#type: "search",
                autocomplete: "off",
                placeholder: hint,
                value: text,
                "data-control": "find",
                oninput: move |event| on_type.call(event.value()),
            }

            if still_to_label > 0 || only_unlabeled || was_used() {
                button {
                    r#type: "button",
                    class: "filter-button",
                    aria_pressed: only_unlabeled,
                    "data-component": "filter-chip",
                    "data-control": "still-to-label",
                    "data-announces": "",
                    onclick: move |_| {
                        was_used.set(true);
                        on_switch.call(!only_unlabeled);
                    },
                    {button}
                }
            }
        }
    }
}
