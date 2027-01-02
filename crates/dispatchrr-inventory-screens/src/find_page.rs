//! Draws the Find page. The page downloads the layout's list and shows the Find
//! screen. If there is no list, a message gives the reason.

use dioxus::prelude::*;
use dispatchrr_core::FluentArgs;
use dispatchrr_inventory::LayoutPart;
use dispatchrr_web_shell::browser::show_from_top;
use dispatchrr_web_shell::words::{message, message_with};

use crate::Find;
use crate::layout_items::{DamagedFile, LayoutItems, Notice};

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
    let try_again = move |_| {
        // If a request is still under way, this line stops it first.
        requests.restart();

        // The button goes away now. Without this line, the keyboard focus would
        // go away with it.
        show_from_top("main");
    };
    let notice = layout.notice();
    let class = notice.is_some().then_some("notice");

    let paragraphs = match &notice {
        Some(notice) => describe(notice, &layout)?,
        None => Vec::new(),
    };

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
            for text in paragraphs.clone() {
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
            Find { list: layout.list, typed: layout.typed, notice: paragraphs }
        }
    }
}

fn describe(notice: &Notice, layout: &LayoutItems) -> Result<Vec<String>> {
    let paragraphs = match notice {
        Notice::GettingList => vec![message("inventory-getting-list")?],
        Notice::CannotDownload => vec![
            message("inventory-no-list")?,
            message("inventory-check-connection")?,
        ],
        Notice::NoConnection(old_list) => {
            let args = date_and_time(layout, old_list.time)?;
            let whole_list = message_with("inventory-no-connection", &args)?;
            [vec![whole_list], describe_files(&old_list.damaged)?].concat()
        }
        Notice::NoNewerList(old_list) => {
            let args = date_and_time(layout, old_list.time)?;
            let whole_list = message_with("inventory-no-newer-list", &args)?;
            [vec![whole_list], describe_files(&old_list.damaged)?].concat()
        }
        Notice::NoFolder => vec![message("inventory-no-folder")?],
        Notice::DamagedFiles(files) => describe_files(files)?,
        Notice::NoList => vec![message("inventory-no-list")?],
    };

    Ok(paragraphs)
}

fn describe_files(files: &[DamagedFile]) -> Result<Vec<String>> {
    files.iter().map(describe_file).collect()
}

fn describe_file(file: &DamagedFile) -> Result<String> {
    let mut args = FluentArgs::new();
    args.set("file", file.name.as_str());

    let text = match (file.part, file.shows_older_records) {
        (LayoutPart::Folder, _) | (_, false) => message_with("inventory-cannot-read-file", &args),
        (LayoutPart::Places, true) => message_with("inventory-old-places", &args),
        (LayoutPart::Cars, true) => message_with("inventory-old-cars", &args),
        (LayoutPart::Locomotives | LayoutPart::DccRecords, true) => {
            message_with("inventory-old-locomotives", &args)
        }
    };

    Ok(text?)
}

fn date_and_time(layout: &LayoutItems, time: f64) -> Result<FluentArgs<'static>> {
    let (date, time) = (layout.date_and_time)(time)?;
    let mut args = FluentArgs::new();
    args.set("date", date);
    args.set("time", time);
    Ok(args)
}
