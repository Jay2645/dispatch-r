//! Draws the bar along the bottom of a phone's screen. The bar has links to
//! Home and to a few jobs. The More button opens a list of the others.

use dioxus::prelude::*;

use crate::frame::{Job, home_link, job_link, list_groups};
use crate::popup::{Popup, close_on_escape, close_others, close_popup, popup_button};
use crate::words::message;

/// The bar has room for Home and this many jobs. If there are too many jobs to
/// fit, the More button gets the last spot on the bar.
const MOST_JOBS: usize = 4;

/// Picks the jobs for the bar. The open job always has a place there.
// TODO: Pick the jobs that a person uses most. For now, everyone has the same
// jobs on the bar, and some people never use those.
fn jobs_on_bar(jobs: &[Job], current: &str) -> Vec<Job> {
    let mut jobs = jobs.to_vec();
    jobs.sort_by_key(|job| !job.is_common);

    if jobs.len() <= MOST_JOBS {
        return jobs;
    }

    let last = MOST_JOBS - 2;
    let open = jobs.iter().position(|job| job.view.name == current);
    let open_or_last = open.unwrap_or(last).max(last);
    let picked = jobs.iter().take(last).chain(jobs.get(open_or_last));
    picked.copied().collect()
}

pub(crate) fn draw_bar(jobs: &[Job], current: &str, open: Signal<Option<Popup>>) -> Element {
    let label = message("web-shell-jobs")?;
    let more = message("web-shell-more")?;
    let more_jobs = message("web-shell-more-jobs")?;
    let home = home_link("bar-link", current)?;
    let on_bar = jobs_on_bar(jobs, current);
    let is_on_bar = |job: &Job| on_bar.iter().any(|other| other.view.name == job.view.name);
    let others: Vec<_> = jobs.iter().filter(|job| !is_on_bar(job)).copied().collect();
    let other_groups = list_groups(&others, current)?;
    let links = on_bar.iter().map(|job| {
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
            onfocusin: move |_| close_others(Popup::MoreJobs, open),
            onkeydown: move |press| close_on_escape(&press.key(), open),
            if open() == Some(Popup::MoreJobs) {
                ul { id: Popup::MoreJobs.id(), class: "more-jobs", tabindex: "-1", aria_label: "{more_jobs}",
                    {other_groups}
                }
            }
            ul { class: "bar-links",
                // If a person opens another view, the keyboard focus moves
                // there and the list closes. If the person clicks the link to
                // the view that is already open, the focus stays on that link.
                // This line closes the list in that case too.
                onclick: move |_| close_popup(open),
                li { {home} }
                {links.into_iter()}
                if !others.is_empty() {
                    li { {popup_button(Popup::MoreJobs, "bar-link", &more, open)} }
                }
            }
        }
    }
}
