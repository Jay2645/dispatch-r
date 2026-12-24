//! Draws the bar along the bottom of a phone's screen. The bar has links to
//! Home and to a few jobs.

use dioxus::prelude::*;

use crate::frame::{Job, home_link, job_link};
use crate::words::message;

/// The bar has room for Home and this many jobs.
const MOST_JOBS: usize = 3;

/// Picks the jobs for the bar. The open job always has a place there.
// TODO: Pick the jobs that a person uses most. For now, the bar has the first
// few jobs in the list, and some people never use those.
fn jobs_on_bar(jobs: &[Job], current: &str) -> Vec<Job> {
    let last = MOST_JOBS - 1;
    let open = jobs.iter().position(|job| job.view.name == current);
    let open_or_last = open.unwrap_or(last).max(last);
    let picked = jobs.iter().take(last).chain(jobs.get(open_or_last));
    picked.copied().collect()
}

pub(crate) fn draw_bar(jobs: &[Job], current: &str) -> Element {
    let label = message("web-shell-jobs")?;
    let home = home_link("bar-link", current)?;
    let jobs = jobs_on_bar(jobs, current);
    let links = jobs.iter().map(|job| {
        let link = job_link("bar-link", job, (job.short_label)()?, current)?;
        rsx! {
            li { key: "{job.view.name}", {link} }
        }
    });
    let links = links.collect::<Result<Vec<_>, _>>()?;

    rsx! {
        nav {
            class: "bottom-bar",
            aria_label: label,
            "data-nav-level": "job",
            "data-chrome": "",
            ul {
                li { {home} }
                {links.into_iter()}
            }
        }
    }
}
