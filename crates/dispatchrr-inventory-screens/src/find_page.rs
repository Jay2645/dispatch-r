//! Draws the Find page. The page downloads the layout's list and shows the Find
//! screen. If there is no list, a message gives the reason.

use dioxus::prelude::*;
use dispatchrr_core::FluentArgs;
use dispatchrr_web_shell::browser::show_from_top;
use dispatchrr_web_shell::words::{message, message_with};

use crate::Find;
use crate::layout_items::{LayoutItems, Notice};

/// Draws the Find screen with the list from the server. While the page is open,
/// it asks the server for a newer list again and again. The caller has to share
/// a [`LayoutItems`] as a [Dioxus](https://dioxuslabs.com/) context.
///
/// TODO: Listen for the server's events. A person then sees changes at once.
/// See section 6 of `docs/architecture/0012-the-public-interface.md`.
#[component]
pub fn FindPage() -> Element {
    let layout: LayoutItems = use_context();
    let mut requests = use_future(move || async move {
        layout.start_over();

        loop {
            layout.ask().await;
            layout.prepare_search().await;
            layout.pause().await;
        }
    });
    let is_newest = use_memo(move || layout.notice().is_none());
    let try_again = move |_| {
        // If a request is still under way, this line stops it first.
        requests.restart();

        // The button goes away now. Without this line, the keyboard focus would
        // go away with it.
        show_from_top("main");
    };
    let notice = layout.notice();
    let class = notice.is_some().then_some("notice");
    let paragraphs = notice.map(|notice| describe(notice, &layout)).transpose()?;

    rsx! {
        if !layout.has_list() {
            document::Title { {message("inventory-find-title")?} }
            // The screen check waits until this heading is not busy. If the box
            // below were busy, a screen reader could skip its message.
            h1 {
                class: "hidden-text",
                aria_busy: notice == Some(Notice::GettingList),
                {message("inventory-find")?}
            }
        }
        // This box stays on the page while its text changes. A screen reader
        // then announces every change.
        div { role: "status", class, "data-announce": "",
            for text in paragraphs.into_iter().flatten() {
                p { {text} }
            }
        }

        if notice == Some(Notice::CannotDownload) {
            button {
                r#type: "button",
                class: "page-button",
                "data-control": "try-again",
                onclick: try_again,
                {message("inventory-try-again")?}
            }
        }

        if layout.has_list() {
            Find { list: layout.list, typed: layout.typed, is_newest }
        }
    }
}

// Returns the paragraphs of the message.
fn describe(notice: Notice, layout: &LayoutItems) -> Result<Vec<String>> {
    let paragraphs = match notice {
        Notice::GettingList => vec![message("inventory-getting-list")?],
        Notice::CannotDownload => vec![
            message("inventory-no-list")?,
            message("inventory-check-connection")?,
        ],
        Notice::NoConnection(time) => {
            let args = date_and_time(layout, time)?;
            vec![message_with("inventory-no-connection", &args)?]
        }
        Notice::NoNewerList(time) => {
            let args = date_and_time(layout, time)?;
            vec![message_with("inventory-no-newer-list", &args)?]
        }
        Notice::NoFolder => vec![
            message("inventory-no-folder")?,
            message("inventory-no-folder-yet")?,
        ],
        // TODO: Say which file is damaged. A person needs to know that to
        // repair the layout.
        Notice::NoList => vec![message("inventory-no-list")?],
    };

    Ok(paragraphs)
}

fn date_and_time(layout: &LayoutItems, time: f64) -> Result<FluentArgs<'static>> {
    let (date, time) = (layout.date_and_time)(time)?;
    let mut args = FluentArgs::new();
    args.set("date", date);
    args.set("time", time);
    Ok(args)
}
