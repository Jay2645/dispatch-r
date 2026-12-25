//! Draws the frame around every screen. The frame lists the jobs that a person
//! can do, such as driving a train or fixing a car.

use dioxus::prelude::*;
use dispatchrr_core::MessageError;

use crate::bottom_bar::draw_bar;
use crate::browser::focus_view;
use crate::icons::{HOME_ICON, draw_icon};
use crate::popup::close_popup;
use crate::settings::{Settings, draw_settings};
use crate::views::{HOME, View, show_view, view_name};
use crate::words::message;

/// Puts the parts of the frame in their places. Each look then adds its own
/// colors, font, and borders.
pub(crate) const STYLE_SHEET: &str = include_str!("frame.css");

/// A job that a person can do in Dispatch-R.
#[derive(Debug, Clone, Copy)]
pub struct Job {
    /// The view that opens when a person picks the job.
    pub view: View,
    /// The group of jobs that this job belongs to.
    pub group: JobGroup,
    /// The value is `true` if most people use the job often. The bottom bar on
    /// a phone shows these jobs first.
    pub is_common: bool,
    /// Looks up the job's name in the reader's language.
    pub label: fn() -> Result<String, MessageError>,
    /// Looks up the job's short name in the reader's language. The name has to
    /// be one short word to fit in the bottom bar on a phone.
    pub short_label: fn() -> Result<String, MessageError>,
    /// Looks up a few words about what a person does in the job, such as "Drive
    /// a train". The first page shows them below the job's name.
    pub summary: fn() -> Result<String, MessageError>,
    /// Describes the shape of the job's icon. This text goes in the `d`
    /// attribute of an SVG `path`. Draw the icon in a square that is 24 units
    /// wide. The page makes each line 2 units thick.
    pub icon: &'static str,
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

/// Holds the frame's list of jobs, so the first page can show the same jobs.
#[derive(Clone, Copy)]
pub(crate) struct ListedJobs(pub Signal<Vec<Job>>);

/// Draws the frame and the view that a web address asks for. In `/#home`, the
/// fragment is `#home`.
///
/// # Errors
///
/// Returns a [`MessageError`] if a message is missing from the text files.
pub fn show_frame(
    home: fn() -> Element,
    jobs: &[Job],
    fragment: &str,
    settings: Settings,
) -> Element {
    share_jobs(jobs);
    let open = use_signal(|| None);
    let home = View {
        name: HOME,
        draw: home,
    };
    let job_views = jobs.iter().map(|job| job.view);
    let views: Vec<_> = [home].into_iter().chain(job_views).collect();
    let skip = message("web-shell-skip")?;
    let program = message("web-shell-page-title")?;
    let current = view_name(fragment);
    let list = list_jobs(jobs, current)?;
    let view = show_view(&views, fragment)?;
    let bar = draw_bar(jobs, current, open)?;
    let settings = draw_settings(settings, open)?;

    rsx! {
        div {
            class: "frame",
            // An open popup covers a part of the page. The popup closes when a
            // person clicks the page or moves the keyboard focus there.
            onclick: move |_| close_popup(open),
            onfocusin: move |_| close_popup(open),
            header { class: "top-bar", "data-topbar": "", "data-chrome": "",
                a {
                    href: "#view",
                    class: "skip-link",
                    "data-control": "skip",
                    // The browser normally adds `#view` to the web address when
                    // someone clicks this link. Dispatch-R would then try to
                    // open a view named `view`. This link leaves the address
                    // alone and moves the keyboard focus to the open view.
                    onclick: |click| {
                        click.prevent_default();
                        focus_view();
                    },
                    {skip}
                }
                // TODO: Show the layout's name here too. A person can then tell
                // which layout the page belongs to. See UI-15 in
                // docs/requirements/screens.md.
                {program}
                {settings}
            }
            {list}
            {view}
        }
        {bar}
    }
}

fn share_jobs(jobs: &[Job]) {
    let ListedJobs(mut listed) = use_context_provider(|| ListedJobs(Signal::new(jobs.to_vec())));

    // A new list draws the first page again. The page does not need that if the
    // list still has the same jobs.
    let names = jobs.iter().map(|job| job.view.name);
    let is_same_list = listed.peek().iter().map(|job| job.view.name).eq(names);

    if !is_same_list {
        listed.set(jobs.to_vec());
    }
}

fn list_jobs(jobs: &[Job], current: &str) -> Element {
    let label = message("web-shell-jobs")?;
    let home = home_link("nav-item", current)?;
    let groups = list_groups(jobs, current)?;

    rsx! {
        nav { class: "jobs", aria_label: label, "data-nav-level": "job", "data-chrome": "",
            ul {
                li { {home} }
                {groups}
            }
        }
    }
}

/// Sorts the jobs into their groups. Each group has its name in the reader's
/// language. A group without jobs is left out.
pub(crate) fn group_jobs(jobs: &[Job]) -> Result<Vec<(String, Vec<&Job>)>, MessageError> {
    let groups = [
        (JobGroup::RunTrains, message("web-shell-run-trains")?),
        (JobGroup::PlanAndBuild, message("web-shell-plan-and-build")?),
        (
            JobGroup::BehindTheScenes,
            message("web-shell-behind-the-scenes")?,
        ),
    ];
    let groups = groups.into_iter().map(|(group, name)| {
        let jobs: Vec<_> = jobs.iter().filter(|job| job.group == group).collect();
        (name, jobs)
    });

    Ok(groups.filter(|(_, jobs)| !jobs.is_empty()).collect())
}

pub(crate) fn list_groups(jobs: &[Job], current: &str) -> Element {
    let groups = group_jobs(jobs)?;
    let groups = groups
        .iter()
        .map(|(name, jobs)| list_group(name, jobs, current));
    let groups = groups.collect::<Result<Vec<_>, _>>()?;
    rsx! { {groups.into_iter()} }
}

fn list_group(name: &str, jobs: &[&Job], current: &str) -> Element {
    let links = jobs.iter().map(|job| {
        let link = job_link("nav-item", job, (job.label)()?, current)?;
        rsx! {
            li { key: "{job.view.name}", {link} }
        }
    });
    let links = links.collect::<Result<Vec<_>, _>>()?;

    rsx! {
        li { key: "{name}",
            span { class: "job-group", "data-component": "nav-group-heading", {name} }
            ul { {links.into_iter()} }
        }
    }
}

pub(crate) fn home_link(component: &str, current: &str) -> Element {
    let label = message("web-shell-home")?;

    rsx! {
        a {
            href: "#{HOME}",
            class: "job-link",
            "data-component": component,
            aria_current: (current == HOME).then_some("page"),
            "data-control": "home",
            "data-home": "",
            {draw_icon(HOME_ICON)}
            {label}
        }
    }
}

pub(crate) fn job_link(component: &str, job: &Job, label: String, current: &str) -> Element {
    let name = job.view.name;

    rsx! {
        a {
            href: "#{name}",
            class: "job-link",
            "data-component": component,
            aria_current: (current == name).then_some("page"),
            "data-control": "job-{name}",
            {draw_icon(job.icon)}
            {label}
        }
    }
}
