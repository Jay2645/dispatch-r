//! Draws the first page that a person sees.

use dioxus::prelude::*;

use crate::frame::{Job, job_link};
use crate::words::message;

/// Draws the first page. The page has a large link for each job. Pass the same
/// jobs to [`show_page`](crate::browser::show_page).
///
/// TODO: Start the page with a search for tasks. See UI-17 in
/// docs/requirements/screens.md.
///
/// # Errors
///
/// Returns an error if a message is missing from the text files.
pub fn show_home(jobs: &[Job]) -> Element {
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

    let links = jobs.iter().map(draw_link);
    let links = links.collect::<Result<Vec<_>, _>>()?;

    rsx! {
        document::Title { {page_title} }
        h1 { {heading} }
        ul { class: "home-jobs", {links.into_iter()} }
    }
}

// The first page is open, so no link here is the link to the open job.
fn draw_link(job: &Job) -> Element {
    let link = job_link("home-job", job, (job.label)()?, "")?;

    rsx! {
        li { key: "{job.view.name}", {link} }
    }
}
