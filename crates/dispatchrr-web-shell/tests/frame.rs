//! Checks the list of jobs that every screen shares.

use dioxus::core::NoOpMutations;
use dioxus::prelude::*;
use dispatchrr_core::MessageError;
use dispatchrr_web_shell::Home;
use dispatchrr_web_shell::frame::{Job, JobGroup, show_frame};
use dispatchrr_web_shell::views::View;
use dispatchrr_web_shell::words::{TEXT_FILES, Words};

const JOBS: &[Job] = &[
    Job {
        view: View {
            name: "shop",
            draw: || rsx! { "Repairs" },
        },
        group: JobGroup::BehindTheScenes,
        label: || Ok("Shop".to_owned()),
    },
    Job {
        view: View {
            name: "yard",
            draw: || rsx! { "Track 1" },
        },
        group: JobGroup::RunTrains,
        label: || Ok("Yard".to_owned()),
    },
];

#[component]
fn Page(fragment: String) -> Element {
    let words = Words::new(TEXT_FILES, &["en-GB".to_owned()])?;
    use_context_provider(|| words);
    show_frame(Home, JOBS, &fragment)
}

fn page_at(fragment: &str) -> String {
    dioxus_ssr::render_element(rsx! { Page { fragment } })
}

fn links_in(page: &str) -> Vec<&str> {
    page.split("<a ").skip(1).collect()
}

#[test]
fn a_person_can_open_every_job_from_every_view() {
    for fragment in ["", "#shop", "#yard", "#no-such-view"] {
        let page = page_at(fragment);

        for address in ["#home", "#shop", "#yard"] {
            let link = format!(r#"<a href="{address}""#);
            assert!(page.contains(&link), "{link} is missing at {fragment:?}");
        }
    }
}

#[test]
fn jobs_are_listed_under_the_name_of_their_group() {
    let page = page_at("");
    let places = ["Run trains", "Yard", "Behind the scenes", "Shop"].map(|word| page.find(word));
    assert!(places.iter().all(Option::is_some), "{page}");
    assert!(places.is_sorted(), "{page}");
}

#[component]
fn PageThatFollowsALink() -> Element {
    let mut fragment = use_signal(|| "#shop");
    use_effect(move || fragment.set("#yard"));
    rsx! { Page { fragment: fragment() } }
}

#[test]
fn a_link_opens_another_view() {
    let mut page = VirtualDom::new(PageThatFollowsALink);
    page.rebuild_in_place();
    assert!(dioxus_ssr::render(&page).contains("Repairs"));

    page.process_events();
    page.render_immediate(&mut NoOpMutations);
    let page = dioxus_ssr::render(&page);
    assert!(page.contains("Track 1"), "{page}");
}

#[test]
fn a_group_without_jobs_is_left_out() {
    assert!(!page_at("").contains("Plan and build"));
}

#[test]
fn only_the_link_to_the_open_view_is_marked() {
    for (fragment, open) in [("", "home"), ("#home", "home"), ("#yard", "job-yard")] {
        let page = page_at(fragment);
        let links = links_in(&page).into_iter();
        let marked: Vec<_> = links
            .filter(|link| link.contains(r#"aria-current="page""#))
            .collect();
        assert_eq!(marked.len(), 1, "{page}");
        let control = format!(r#"data-control="{open}""#);
        assert!(marked[0].contains(&control), "{page}");
    }

    let not_found = page_at("#no-such-view");
    assert!(!not_found.contains("aria-current"), "{not_found}");
}

#[test]
fn the_first_link_skips_to_the_main_content() {
    let page = page_at("#yard");
    let links = links_in(&page);
    assert!(links[0].starts_with(r##"href="#view""##), "{page}");
    assert!(page.contains(r#"<main id="view""#), "{page}");
}

#[component]
fn PageWithABrokenJob() -> Element {
    let words = Words::new(TEXT_FILES, &["en-GB".to_owned()])?;
    use_context_provider(|| words);
    let broken = Job {
        view: View {
            name: "shop",
            draw: Home,
        },
        group: JobGroup::BehindTheScenes,
        label: || Err(MessageError::Missing("no-such-job".to_owned())),
    };

    match show_frame(Home, &[broken], "") {
        Ok(_) => rsx! { "A job has no name, but Dispatch-R did not return an error." },
        Err(problem) => rsx! { "{problem}" },
    }
}

#[test]
fn a_job_without_a_name_is_reported() {
    let page = dioxus_ssr::render_element(rsx! { PageWithABrokenJob {} });
    assert!(page.contains("no-such-job"), "{page}");
}
