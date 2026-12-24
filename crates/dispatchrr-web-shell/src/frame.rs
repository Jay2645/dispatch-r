//! Draws the frame around every screen. The frame lists the jobs that a person
//! can do, such as driving a train or fixing a car.
//!
//! TODO: show this frame when someone opens Dispatch-R in a browser. The links
//! in the list of jobs are too small to tap, so they need a style first.

use dioxus::prelude::*;
use dispatchrr_core::MessageError;

use crate::browser::focus_view;
use crate::views::{HOME, View, show_view, view_name};
use crate::words::message;

/// A job that a person can do in Dispatch-R.
#[derive(Debug, Clone, Copy)]
pub struct Job {
    /// The view that opens when a person picks the job.
    pub view: View,
    /// The group of jobs that this job belongs to.
    pub group: JobGroup,
    /// Looks up the job's name in the reader's language.
    pub label: fn() -> Result<String, MessageError>,
}

/// A group in the list of jobs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JobGroup {
    /// Jobs for running trains, such as dispatching.
    RunTrains,
    /// Jobs that get the layout ready, such as writing a timetable.
    PlanAndBuild,
    /// Jobs such as fixing cars and changing Dispatch-R's settings.
    BehindTheScenes,
}

/// Draws the frame and the view that a web address asks for. In `/#home`, the
/// fragment is `#home`.
///
/// # Errors
///
/// Returns a [`MessageError`] if a message is missing from the text files.
pub fn show_frame(home: fn() -> Element, jobs: &[Job], fragment: &str) -> Element {
    let home = View {
        name: HOME,
        draw: home,
    };
    let job_views = jobs.iter().map(|job| job.view);
    let views: Vec<_> = [home].into_iter().chain(job_views).collect();
    let skip = message("web-shell-skip")?;
    let list = list_jobs(jobs, view_name(fragment))?;
    let view = show_view(&views, fragment)?;

    rsx! {
        header {
            a {
                href: "#view",
                "data-control": "skip",
                // The browser normally adds `#view` to the web address when
                // someone clicks this link. Dispatch-R would then try to open a
                // view named `view`. This link leaves the address alone and
                // moves the keyboard focus to the open view.
                onclick: |click| {
                    click.prevent_default();
                    focus_view();
                },
                {skip}
            }
        }
        {list}
        {view}
    }
}

fn list_jobs(jobs: &[Job], current: &str) -> Element {
    let label = message("web-shell-jobs")?;
    let home = message("web-shell-home")?;
    let groups = [
        (JobGroup::RunTrains, message("web-shell-run-trains")?),
        (JobGroup::PlanAndBuild, message("web-shell-plan-and-build")?),
        (
            JobGroup::BehindTheScenes,
            message("web-shell-behind-the-scenes")?,
        ),
    ];
    let groups = groups
        .iter()
        .filter(|(group, _)| jobs.iter().any(|job| job.group == *group))
        .map(|(group, name)| list_group(jobs, *group, name, current));
    let groups = groups.collect::<Result<Vec<_>, _>>()?;

    rsx! {
        nav { aria_label: label, "data-nav-level": "job",
            ul {
                li {
                    a {
                        href: "#{HOME}",
                        aria_current: (current == HOME).then_some("page"),
                        "data-control": "home",
                        "data-home": "",
                        {home}
                    }
                }
                {groups.into_iter()}
            }
        }
    }
}

fn list_group(jobs: &[Job], group: JobGroup, name: &str, current: &str) -> Element {
    let links = jobs
        .iter()
        .filter(|job| job.group == group)
        .map(|job| link_to(job, current));
    let links = links.collect::<Result<Vec<_>, _>>()?;

    rsx! {
        li { key: "{name}",
            {name}
            ul { {links.into_iter()} }
        }
    }
}

fn link_to(job: &Job, current: &str) -> Element {
    let name = job.view.name;
    let label = (job.label)()?;

    rsx! {
        li { key: "{name}",
            a {
                href: "#{name}",
                aria_current: (current == name).then_some("page"),
                "data-control": "job-{name}",
                {label}
            }
        }
    }
}
