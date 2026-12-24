//! This example opens a page that lists all the jobs in Dispatch-R. When you
//! click a job, a page opens with the name of that job at the top.
//!
//! ```sh
//! dx serve --web --package dispatchrr-web-shell --example every_job
//! ```

use dioxus::prelude::*;
use dispatchrr_core::{MessageError, TextFile};
use dispatchrr_look_friendly::STYLE_SHEET;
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
        label: || message("example-drive"),
        short_label: || message("example-drive"),
    },
    Job {
        view: View {
            name: "paperwork",
            draw: || example_view(message("example-paperwork")),
        },
        group: JobGroup::RunTrains,
        label: || message("example-paperwork"),
        short_label: || message("example-short-paperwork"),
    },
    Job {
        view: View {
            name: "dispatch",
            draw: || example_view(message("example-dispatch")),
        },
        group: JobGroup::RunTrains,
        label: || message("example-dispatch"),
        short_label: || message("example-dispatch"),
    },
    Job {
        view: View {
            name: "yard",
            draw: || example_view(message("example-yard")),
        },
        group: JobGroup::RunTrains,
        label: || message("example-yard"),
        short_label: || message("example-yard"),
    },
    Job {
        view: View {
            name: "schedules",
            draw: || example_view(message("example-schedules")),
        },
        group: JobGroup::PlanAndBuild,
        label: || message("example-schedules"),
        short_label: || message("example-short-schedules"),
    },
    Job {
        view: View {
            name: "setup",
            draw: || example_view(message("example-setup")),
        },
        group: JobGroup::PlanAndBuild,
        label: || message("example-setup"),
        short_label: || message("example-short-setup"),
    },
    Job {
        view: View {
            name: "shop",
            draw: || example_view(message("example-shop")),
        },
        group: JobGroup::BehindTheScenes,
        label: || message("example-shop"),
        short_label: || message("example-shop"),
    },
    Job {
        view: View {
            name: "settings",
            draw: || example_view(message("example-settings")),
        },
        group: JobGroup::BehindTheScenes,
        label: || message("example-settings"),
        short_label: || message("example-settings"),
    },
];

fn main() {
    dioxus::launch(page);
}

fn page() -> Element {
    let files = [TEXT_FILES, EXAMPLE_TEXT_FILES].concat();
    show_page(
        &files,
        STYLE_SHEET,
        || example_view(message("example-home")),
        JOBS,
    )
}

fn example_view(heading: Result<String, MessageError>) -> Element {
    let heading = heading?;

    rsx! {
        document::Title { "{heading} - Dispatch-R" }
        h1 { {heading} }
    }
}
