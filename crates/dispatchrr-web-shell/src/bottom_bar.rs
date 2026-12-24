//! Draws the bar along the bottom of a phone's screen. The bar has links to
//! Home and to a few jobs. The More jobs button opens a list of the others.

use dioxus::core::queue_effect;
use dioxus::prelude::*;

use crate::browser::focus_in_frame;
use crate::frame::{Job, home_link, job_link, list_groups};
use crate::icons::{MORE_ICON, draw_icon};
use crate::words::message;

/// The bar has room for Home and this many jobs. If there are too many jobs to
/// fit, the More jobs button gets the last spot on the bar.
const MOST_JOBS: usize = 3;

/// Picks the jobs for the bar. The open job always has a place there.
// TODO: Pick the jobs that a person uses most. For now, the bar has the first
// few jobs in the list, and some people never use those.
fn jobs_on_bar(jobs: &[Job], current: &str) -> Vec<Job> {
    if jobs.len() <= MOST_JOBS {
        return jobs.to_vec();
    }

    let last = MOST_JOBS - 2;
    let open = jobs.iter().position(|job| job.view.name == current);
    let open_or_last = open.unwrap_or(last).max(last);
    let picked = jobs.iter().take(last).chain(jobs.get(open_or_last));
    picked.copied().collect()
}

pub(crate) fn draw_bar(jobs: &[Job], current: &str, mut list_is_open: Signal<bool>) -> Element {
    let label = message("web-shell-jobs")?;
    let more = message("web-shell-more-jobs")?;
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
            onkeydown: move |press| {
                if press.key() == Key::Escape && list_is_open() {
                    list_is_open.set(false);
                    queue_effect(|| focus_in_frame("[data-control=more-jobs]"));
                }
            },
            if list_is_open() {
                ul { id: "more-jobs", class: "more-jobs", tabindex: "-1", aria_label: "{more}",
                    {other_groups}
                }
            }
            ul { class: "bar-links",
                // If a person opens another view, the keyboard focus moves
                // there and the list closes. If the person clicks the link to
                // the view that is already open, the focus stays on that link.
                // This line closes the list in that case too.
                onclick: move |_| list_is_open.set(false),
                li { {home} }
                {links.into_iter()}
                if !others.is_empty() {
                    li { {more_button(more, list_is_open)} }
                }
            }
        }
    }
}

fn more_button(label: String, mut list_is_open: Signal<bool>) -> Element {
    rsx! {
        button {
            r#type: "button",
            class: "job-link",
            "data-component": "bar-link",
            "data-control": "more-jobs",
            aria_expanded: list_is_open(),
            aria_controls: list_is_open().then_some("more-jobs"),
            onclick: move |click| {
                click.stop_propagation();
                list_is_open.toggle();

                if list_is_open() {
                    queue_effect(|| focus_in_frame("#more-jobs"));
                }
            },
            {draw_icon(MORE_ICON)}
            {label}
        }
    }
}
