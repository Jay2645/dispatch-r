//! This example opens a page that lists all the jobs in Dispatch-R. When you
//! click a job, a page opens with the name of that job at the top.
//!
//! ```sh
//! dx serve --web --package dispatchrr-web-shell --example every_job
//! ```

use dioxus::prelude::*;
use dispatchrr_core::{MessageError, TextFile};
use dispatchrr_look_friendly::STYLE_SHEET;
use dispatchrr_web_shell::Home;
use dispatchrr_web_shell::browser::show_page;
use dispatchrr_web_shell::frame::{Job, JobGroup};
use dispatchrr_web_shell::views::View;
use dispatchrr_web_shell::words::{TEXT_FILES, message};

const EXAMPLE_TEXT_FILES: &[TextFile] = &[
    TextFile {
        language: "en-GB",
        path: "crates/dispatchrr-web-shell/i18n/en-GB/example.ftl",
        text: include_str!("../i18n/en-GB/example.ftl"),
    },
    TextFile {
        language: "en-US",
        path: "crates/dispatchrr-web-shell/i18n/en-US/example.ftl",
        text: include_str!("../i18n/en-US/example.ftl"),
    },
];

const JOBS: &[Job] = &[
    Job {
        view: View {
            name: "drive",
            draw: || example_view(message("example-drive")),
        },
        group: JobGroup::RunTrains,
        is_common: true,
        label: || message("example-drive"),
        short_label: || message("example-drive"),
        summary: || message("example-drive-summary"),
        icon: "M3 15V6h6v3h12v6zM2 6h8M16 9V5h2v4M4.75 17.75a2.25 2.25 0 104.5 0 2.25 2.25 0 10-4.5 0M14.25 17.75a2.25 2.25 0 104.5 0 2.25 2.25 0 10-4.5 0",
    },
    Job {
        view: View {
            name: "switch-list",
            draw: || example_view(message("example-switch-list")),
        },
        group: JobGroup::RunTrains,
        is_common: false,
        label: || message("example-switch-list"),
        short_label: || message("example-switch-list"),
        summary: || message("example-switch-list-summary"),
        icon: "M3 8h18v3a2 2 0 000 4v3H3v-3a2 2 0 000-4z",
    },
    Job {
        view: View {
            name: "dispatch",
            draw: || example_view(message("example-dispatch")),
        },
        group: JobGroup::RunTrains,
        is_common: true,
        label: || message("example-dispatch"),
        short_label: || message("example-dispatch"),
        summary: || message("example-dispatch-summary"),
        icon: "M9 6a3 3 0 016 0v6a3 3 0 01-6 0zM12 15v6M8 21h8",
    },
    Job {
        view: View {
            name: "yard",
            draw: || example_view(message("example-yard")),
        },
        group: JobGroup::RunTrains,
        is_common: false,
        label: || message("example-yard"),
        short_label: || message("example-yard"),
        summary: || message("example-yard-summary"),
        icon: "M3 17h18M3 7h8l6 10",
    },
    Job {
        view: View {
            name: "schedules",
            draw: || example_view(message("example-schedules")),
        },
        group: JobGroup::PlanAndBuild,
        is_common: false,
        label: || message("example-schedules"),
        short_label: || message("example-short-schedules"),
        summary: || message("example-schedules-summary"),
        icon: "M8 4h8a2 2 0 012 2v13a2 2 0 01-2 2H8a2 2 0 01-2-2V6a2 2 0 012-2zM9 4h6v3H9zM9 12h6M9 16h6",
    },
    Job {
        view: View {
            name: "setup",
            draw: || example_view(message("example-setup")),
        },
        group: JobGroup::PlanAndBuild,
        is_common: false,
        label: || message("example-setup"),
        short_label: || message("example-short-setup"),
        summary: || message("example-setup-summary"),
        icon: "M3 20L20 3v17zM9 17l-1-2M13 17l-1-2M17 17l-1-2",
    },
    Job {
        view: View {
            name: "shop",
            draw: || example_view(message("example-shop")),
        },
        group: JobGroup::BehindTheScenes,
        is_common: true,
        label: || message("example-shop"),
        short_label: || message("example-shop"),
        summary: || message("example-shop-summary"),
        icon: "M4 5h16v6H4zM4 13h16v6H4zM10 8h4M10 16h4",
    },
    Job {
        view: View {
            name: "settings",
            draw: || example_view(message("example-settings")),
        },
        group: JobGroup::BehindTheScenes,
        is_common: false,
        label: || message("example-settings"),
        short_label: || message("example-settings"),
        summary: || message("example-settings-summary"),
        icon: "M5 21V5h9v16M14 9h5v12M8 9h3M8 13h3M8 17h3",
    },
];

fn main() {
    dioxus::launch(page);
}

fn page() -> Element {
    let files = [TEXT_FILES, EXAMPLE_TEXT_FILES].concat();
    show_page(&files, STYLE_SHEET, Home, JOBS)
}

fn example_view(heading: Result<String, MessageError>) -> Element {
    let heading = heading?;

    rsx! {
        document::Title { "{heading} - Dispatch-R" }
        h1 { {heading} }
    }
}
