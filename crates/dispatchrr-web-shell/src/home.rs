//! Draws the first page that a person sees.

use dioxus::prelude::*;

use crate::words::message;

/// Draws the first page.
#[component]
pub fn Home() -> Element {
    let page_title = message("web-shell-page-title")?;
    let heading = message("web-shell-home")?;
    let no_screens = message("web-shell-no-screens")?;

    rsx! {
        document::Title { {page_title} }
        main {
            h1 { {heading} }
            p { {no_screens} }
        }
    }
}
