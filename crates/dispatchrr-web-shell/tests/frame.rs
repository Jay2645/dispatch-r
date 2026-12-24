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
        short_label: || Ok("Shop".to_owned()),
    },
    Job {
        view: View {
            name: "yard",
            draw: || rsx! { "Track 1" },
        },
        group: JobGroup::RunTrains,
        label: || Ok("Yard".to_owned()),
        short_label: || Ok("Yard".to_owned()),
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
        let control = format!(r#"data-control="{open}""#);

        let links = links_in(&page).into_iter();
        let marked = links.filter(|link| link.contains(r#"aria-current="page""#));
        let marked: Vec<_> = marked.collect();
        assert_eq!(
            marked.len(),
            2,
            "The list and the bar should each mark the open page: {page}"
        );
        assert!(marked.iter().all(|link| link.contains(&control)), "{page}");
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
        short_label: || Ok("Shop".to_owned()),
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

const fn plain_job(name: &'static str) -> Job {
    Job {
        view: View {
            name,
            draw: || rsx! { "A screen" },
        },
        group: JobGroup::RunTrains,
        label: || Ok("A long name".to_owned()),
        short_label: || Ok("Short".to_owned()),
    }
}

const MANY_JOBS: &[Job] = &[
    plain_job("drive"),
    plain_job("paperwork"),
    plain_job("dispatch"),
    plain_job("yard"),
    plain_job("shop"),
];

#[component]
fn PageWithManyJobs(fragment: String) -> Element {
    let words = Words::new(TEXT_FILES, &["en-GB".to_owned()])?;
    use_context_provider(|| words);
    show_frame(Home, MANY_JOBS, &fragment)
}

#[test]
fn the_open_job_is_always_on_the_bottom_bar() {
    let cases = [
        ("", ["#home", "#drive", "#paperwork", "#dispatch"]),
        ("#drive", ["#home", "#drive", "#paperwork", "#dispatch"]),
        ("#shop", ["#home", "#drive", "#paperwork", "#shop"]),
    ];

    for (fragment, addresses) in cases {
        let page = dioxus_ssr::render_element(rsx! { PageWithManyJobs { fragment } });
        let (_, bar) = page.split_once("bottom-bar").unwrap_or_default();
        let links = links_in(bar);
        assert_eq!(links.len(), addresses.len(), "{bar}");

        for (link, address) in links.iter().zip(addresses) {
            assert!(link.starts_with(&format!(r#"href="{address}""#)), "{bar}");
        }

        assert!(bar.contains("Short"), "{bar}");
        assert!(!bar.contains("A long name"), "{bar}");
    }
}
