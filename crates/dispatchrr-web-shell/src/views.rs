//! Shows the view that a web address asks for. Every view has its own web
//! address, such as `/#home`. People can bookmark a view, link to it, and use
//! the browser's Back button.
//!
//! Dispatch-R picks the view itself instead of using the
//! [Dioxus](https://dioxuslabs.com/) router. The router's list of views is
//! fixed when the program is built, but people can switch modules on and off
//! while Dispatch-R is running.

use dioxus::prelude::*;

use crate::words::message;

/// Dispatch-R opens this view first.
pub const HOME: &str = "home";

/// A view that a person can open.
#[derive(Debug, Clone, Copy)]
pub struct View {
    /// The address `/#shop` opens the view named `shop`.
    pub name: &'static str,
    /// Draws the title and the contents of the view.
    pub draw: fn() -> Element,
}

/// Draws the view that a web address asks for. In `/#home`, the fragment is
/// `#home`.
///
/// # Errors
///
/// This function always returns `Ok`. If a view has an error, Dioxus hands the
/// error to the nearest `ErrorBoundary` around the view.
pub fn show_view(views: &[View], fragment: &str) -> Element {
    let name = view_name(fragment);
    let view = views.iter().find(|view| view.name == name);
    let draw_view = view.map_or(NoSuchView as fn() -> Element, |view| view.draw);

    rsx! {
        main { id: "view", tabindex: "-1", draw_view {} }
    }
}

pub(crate) fn view_name(fragment: &str) -> &str {
    let name = fragment.trim_start_matches('#');
    if name.is_empty() { HOME } else { name }
}

#[component]
fn NoSuchView() -> Element {
    let page_title = message("web-shell-no-such-view-title")?;
    let heading = message("web-shell-no-such-view")?;
    let go_home = message("web-shell-go-home")?;

    rsx! {
        document::Title { {page_title} }
        h1 { {heading} }
        p {
            a { href: "#{HOME}", "data-control": "go-home", "data-home": "", {go_home} }
        }
    }
}
