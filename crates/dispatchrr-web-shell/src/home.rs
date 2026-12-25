//! Draws the first page that a person sees.

use dioxus::core::anyhow;
use dioxus::prelude::*;

use crate::frame::{Job, ListedJobs, group_jobs};
use crate::words::message;

/// Draws the first page. The page has a card for each job in the frame, under
/// the name of the job's group.
///
/// TODO: Start the page with the question "What do you want to do?", a search
/// for tasks, and buttons for common tasks. See UI-17 in
/// docs/requirements/screens.md. The page also needs links to the clocks and to
/// the arrival boards.
///
/// # Errors
///
/// Returns an error if no frame is around the page, or if a message is missing
/// from the text files.
#[component]
pub fn Home() -> Element {
    let ListedJobs(jobs) =
        try_use_context().ok_or_else(|| anyhow!("The first page has no frame around it."))?;
    let jobs = jobs.read();
    let page_title = message("web-shell-page-title")?;
    let heading = message("web-shell-home")?;

    if jobs.is_empty() {
        let no_screens = message("web-shell-no-screens")?;

        return rsx! {
            document::Title { {page_title} }
            h1 { {heading} }
            p { {no_screens} }
        };
    }

    let groups = group_jobs(&jobs)?;
    let groups = groups.iter().map(|(name, jobs)| draw_group(name, jobs));
    let groups = groups.collect::<Result<Vec<_>, _>>()?;

    rsx! {
        document::Title { {page_title} }
        h1 { {heading} }
        {groups.into_iter()}
    }
}

fn draw_group(name: &str, jobs: &[&Job]) -> Element {
    let cards = jobs.iter().map(|job| draw_card(job));
    let cards = cards.collect::<Result<Vec<_>, _>>()?;

    rsx! {
        section { key: "{name}",
            h2 { class: "job-group job-cards-heading", {name} }
            ul { class: "job-cards", {cards.into_iter()} }
        }
    }
}

fn draw_card(job: &Job) -> Element {
    let name = job.view.name;
    let label = (job.label)()?;
    let summary = (job.summary)()?;

    rsx! {
        li { key: "{name}",
            a {
                href: "#{name}",
                class: "job-card",
                "data-component": "job-card",
                "data-control": "card-{name}",
                span { class: "job-name", {label} }
                " "
                span { class: "job-summary", {summary} }
            }
        }
    }
}
