//! Opens and closes the frame's popups. For example, the More jobs button opens
//! a list of jobs. Only one popup is open at a time.
//!
//! TODO: Let the browser open and close the popups. HTML has a `popover`
//! attribute for that, but some people's browsers are too old to support it.
//! This file will need much less code after that change.

use dioxus::core::queue_effect;
use dioxus::prelude::*;

use crate::browser::focus_in_frame;
use crate::icons::{MORE_ICON, draw_icon};

/// A list that opens on top of the page.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Popup {
    MoreJobs,
}

impl Popup {
    /// Returns the popup's `id`. The popup's button has the same text in its
    /// `data-control` attribute.
    pub(crate) const fn id(self) -> &'static str {
        match self {
            Self::MoreJobs => "more-jobs",
        }
    }

    const fn icon(self) -> &'static str {
        match self {
            Self::MoreJobs => MORE_ICON,
        }
    }
}

pub(crate) fn close_popup(mut open: Signal<Option<Popup>>) {
    if open().is_some() {
        open.set(None);
    }
}

/// Closes the open popup when a person presses Escape. The keyboard focus goes
/// back to the button that opened the popup.
pub(crate) fn close_on_escape(key: &Key, mut open: Signal<Option<Popup>>) {
    let Some(popup) = open() else {
        return;
    };

    if *key == Key::Escape {
        open.set(None);
        queue_effect(move || focus_in_frame(&format!("[data-control={}]", popup.id())));
    }
}

/// Draws the button that opens and closes a popup.
pub(crate) fn popup_button(
    popup: Popup,
    class: &str,
    component: &str,
    label: &str,
    mut open: Signal<Option<Popup>>,
) -> Element {
    let is_open = open() == Some(popup);

    rsx! {
        button {
            r#type: "button",
            class,
            "data-component": component,
            "data-control": popup.id(),
            aria_expanded: is_open,
            aria_controls: is_open.then_some(popup.id()),
            onclick: move |click| {
                // A click on the More jobs button opens the list of jobs. The
                // same click would then reach the bottom bar and close the list
                // again. This line stops the click at the button.
                click.stop_propagation();

                if open() == Some(popup) {
                    open.set(None);
                    return;
                }

                open.set(Some(popup));
                queue_effect(move || focus_in_frame(&format!("#{}", popup.id())));
            },
            {draw_icon(popup.icon())}
            {label}
        }
    }
}
