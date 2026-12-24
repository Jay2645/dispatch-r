//! Checks the list of jobs that every screen shares.

use std::any::Any;
use std::rc::Rc;

use dioxus::core::{ElementId, Mutation, Mutations, NoOpMutations};
use dioxus::prelude::*;
use dioxus_html::{
    PlatformEventData, SerializedFocusData, SerializedHtmlEventConverter, SerializedKeyboardData,
    SerializedMouseData, set_event_converter,
};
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
        icon: "M3 17h18",
    },
    Job {
        view: View {
            name: "yard",
            draw: || rsx! { "Track 1" },
        },
        group: JobGroup::RunTrains,
        label: || Ok("Yard".to_owned()),
        short_label: || Ok("Yard".to_owned()),
        icon: "M3 17h18",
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
        let (_, list) = page.split_once(r#"class="jobs""#).unwrap_or_default();
        let (list, _) = list.split_once("</nav>").unwrap_or_default();

        for address in ["#home", "#shop", "#yard"] {
            let link = format!(r#"<a href="{address}""#);
            assert!(
                list.contains(&link),
                "The page for {fragment:?} should list {link}"
            );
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
fn a_job_has_its_icon_in_the_list_and_on_the_bar() {
    let page = page_at("");
    assert_eq!(page.matches(r#"<path d="M3 17h18""#).count(), 4, "{page}");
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
        icon: "M3 17h18",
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
        icon: "M3 17h18",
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
fn PageWithManyJobs(count: usize, fragment: String) -> Element {
    let words = Words::new(TEXT_FILES, &["en-GB".to_owned()])?;
    use_context_provider(|| words);
    let jobs: Vec<_> = MANY_JOBS.iter().take(count).copied().collect();
    show_frame(Home, &jobs, &fragment)
}

fn bar_at(count: usize, fragment: &str) -> String {
    let page = dioxus_ssr::render_element(rsx! { PageWithManyJobs { count, fragment } });
    let (_, bar) = page.split_once("bottom-bar").unwrap_or_default();
    bar.to_owned()
}

#[test]
fn the_open_job_is_always_on_the_bottom_bar() {
    let cases = [
        ("", ["#home", "#drive", "#paperwork"]),
        ("#drive", ["#home", "#drive", "#paperwork"]),
        ("#shop", ["#home", "#drive", "#shop"]),
    ];

    for (fragment, addresses) in cases {
        let bar = bar_at(5, fragment);
        let links = links_in(&bar);
        assert_eq!(links.len(), addresses.len(), "{bar}");

        for (link, address) in links.iter().zip(addresses) {
            assert!(link.starts_with(&format!(r#"href="{address}""#)), "{bar}");
        }

        assert!(bar.contains("Short"), "{bar}");
        assert!(!bar.contains("A long name"), "{bar}");
    }
}

#[test]
fn a_bar_with_room_for_every_job_has_no_more_jobs_button() {
    let bar = bar_at(3, "");
    assert_eq!(links_in(&bar).len(), 4, "{bar}");
    assert!(!bar.contains("<button"), "{bar}");
}

fn element_that_listens_for(name: &str, changes: &Mutations) -> Option<ElementId> {
    changes.edits.iter().find_map(|change| match change {
        Mutation::NewEventListener { name: event, id } if event == name => Some(*id),
        _ => None,
    })
}

fn more_jobs_button(changes: &Mutations) -> Option<ElementId> {
    changes.edits.iter().find_map(|change| match change {
        Mutation::SetAttribute { name, id, .. } if *name == "aria-expanded" => Some(*id),
        _ => None,
    })
}

fn send(page: &VirtualDom, id: ElementId, event: &str, data: PlatformEventData) {
    let data: Rc<dyn Any> = Rc::new(data);
    page.runtime()
        .handle_event(event, Event::new(data, true), id);
}

fn click(page: &VirtualDom, id: ElementId) {
    let data = PlatformEventData::new(Box::new(SerializedMouseData::default()));
    send(page, id, "click", data);
}

fn press(page: &VirtualDom, id: ElementId, key: Key) {
    let place = Location::Standard;
    let none = Modifiers::empty();
    let data = SerializedKeyboardData::new(key, Code::Unidentified, place, false, none, false);
    send(page, id, "keydown", PlatformEventData::new(Box::new(data)));
}

fn page_with_five_jobs() -> (VirtualDom, Mutations) {
    set_event_converter(Box::new(SerializedHtmlEventConverter));
    let props = PageWithManyJobsProps {
        count: 5,
        fragment: String::new(),
    };
    let mut page = VirtualDom::new_with_props(PageWithManyJobs, props);
    let changes = page.rebuild_to_vec();
    (page, changes)
}

fn draw_bar_again(page: &mut VirtualDom) -> String {
    page.render_immediate(&mut NoOpMutations);
    let page = dioxus_ssr::render(page);
    let (_, bar) = page.split_once("bottom-bar").unwrap_or_default();
    bar.to_owned()
}

fn count_links_on_bar(page: &mut VirtualDom) -> usize {
    links_in(&draw_bar_again(page)).len()
}

#[test]
fn the_more_jobs_button_opens_and_closes_a_list_of_the_other_jobs() {
    let (mut page, changes) = page_with_five_jobs();
    let button = more_jobs_button(&changes).expect("The bar should have a More jobs button.");
    let frame = element_that_listens_for("focusin", &changes)
        .expect("The list should close when the keyboard focus moves to the page.");
    let bar = element_that_listens_for("keydown", &changes)
        .expect("The list should close when someone presses Escape.");
    let focus_on_page = |page: &VirtualDom| {
        let data = PlatformEventData::new(Box::new(SerializedFocusData::default()));
        send(page, frame, "focusin", data);
    };
    let ways_to_close: [&dyn Fn(&VirtualDom); 4] = [
        &|page| click(page, button),
        &|page| click(page, frame),
        &focus_on_page,
        &|page| press(page, bar, Key::Escape),
    ];

    // The bar always has links to Home and two jobs. The open list has links to
    // the other three jobs.
    for close in ways_to_close {
        click(&page, button);
        assert_eq!(count_links_on_bar(&mut page), 6);

        close(&page);
        assert_eq!(count_links_on_bar(&mut page), 3);
    }

    // If a person presses a key other than Escape, the list stays open. A click
    // on the button then closes the list.
    click(&page, button);
    assert_eq!(count_links_on_bar(&mut page), 6);
    press(&page, bar, Key::Tab);
    click(&page, button);
    assert_eq!(count_links_on_bar(&mut page), 3);
}

#[test]
fn a_screen_reader_can_tell_if_the_list_of_other_jobs_is_open() {
    let (mut page, changes) = page_with_five_jobs();
    let button = more_jobs_button(&changes).expect("The bar should have a More jobs button.");

    let closed = draw_bar_again(&mut page);
    assert!(closed.contains("aria-expanded=false"), "{closed}");
    assert!(!closed.contains("aria-controls"), "{closed}");

    click(&page, button);
    let open = draw_bar_again(&mut page);
    assert!(open.contains("aria-expanded=true"), "{open}");
    assert!(open.contains(r#"aria-controls="more-jobs""#), "{open}");
    assert!(open.contains(r#"<ul id="more-jobs""#), "{open}");
}

#[test]
fn the_more_jobs_button_has_an_icon_of_four_squares() {
    let bar = bar_at(5, "");
    let (_, button) = bar.split_once("<button").unwrap();
    assert_eq!(button.matches("h4v4").count(), 4, "{button}");
}

#[test]
fn everything_on_the_bar_has_an_icon_that_a_screen_reader_skips() {
    let bar = bar_at(5, "");
    let icon = r#"<svg class="icon" viewBox="0 0 24 24" aria-hidden="true">"#;
    assert_eq!(bar.matches(icon).count(), 4, "{bar}");
}
