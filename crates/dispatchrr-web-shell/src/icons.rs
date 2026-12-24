//! Draws the icons for Home, the jobs, and the More jobs button.
//!
//! Dispatch-R has its own icons to keep the page small. The `lucide-dioxus`
//! crate has some of these icons, but it adds 11% to the size of the page that
//! a phone downloads. That crate turns on parts of
//! [Dioxus](https://dioxuslabs.com/) that the page does not use. The
//! `dioxus-free-icons` crate has the same problem.

use dioxus::prelude::*;

pub(crate) const HOME_ICON: &str = "M3 11L12 3l9 8v10h-6v-6H9v6H3z";
pub(crate) const MORE_ICON: &str = "M5 5h4v4H5zM15 5h4v4h-4zM5 15h4v4H5zM15 15h4v4h-4z";

pub(crate) fn draw_icon(lines: &str) -> Element {
    rsx! {
        svg { class: "icon", view_box: "0 0 24 24", "aria-hidden": "true",
            path { d: lines }
        }
    }
}
