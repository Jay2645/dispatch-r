//! Checks the frame that every screen shares.

mod common;

use std::any::Any;
use std::cell::RefCell;
use std::rc::Rc;

use dioxus::core::{AttributeValue, ElementId, Mutation, Mutations, NoOpMutations};
use dioxus::prelude::*;
use dioxus_html::{
    PlatformEventData, SerializedFocusData, SerializedFormData, SerializedHtmlEventConverter,
    SerializedKeyboardData, SerializedMouseData, set_event_converter,
};
use dispatchrr_core::MessageError;
use dispatchrr_web_shell::Home;
use dispatchrr_web_shell::frame::{Job, JobGroup, show_frame};
use dispatchrr_web_shell::settings::Settings;
use dispatchrr_web_shell::views::View;
use dispatchrr_web_shell::words::{TEXT_FILES, Words};

use common::use_settings;

const JOBS: &[Job] = &[
    Job {
        view: View {
            name: "shop",
            draw: || rsx! { "Repairs" },
        },
        group: JobGroup::BehindTheScenes,
        is_common: false,
        label: || Ok("Shop".to_owned()),
        short_label: || Ok("Shop".to_owned()),
        summary: || Ok("Do a job".to_owned()),
        icon: "M3 17h18",
    },
    Job {
        view: View {
            name: "yard",
            draw: || rsx! { "Track 1" },
        },
        group: JobGroup::RunTrains,
        is_common: false,
        label: || Ok("Yard".to_owned()),
        short_label: || Ok("Yard".to_owned()),
        summary: || Ok("Do a job".to_owned()),
        icon: "M3 17h18",
    },
];

#[component]
fn Page(fragment: String) -> Element {
    let words = Words::new(TEXT_FILES, &["en-GB".to_owned()])?;
    use_context_provider(|| words);
    show_frame(Home, JOBS, &fragment, use_settings())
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
fn every_page_has_a_settings_button_and_a_closed_panel() {
    for fragment in ["", "#yard", "#no-such-view"] {
        let page = page_at(fragment);
        let (_, button) = page.split_once(r#"data-control="your-settings""#).unwrap();
        assert!(button.starts_with(" aria-expanded=false"), "{page}");
        assert!(!page.contains(r#"id="your-settings""#), "{page}");
    }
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
        is_common: false,
        label: || Err(MessageError::Missing("no-such-job".to_owned())),
        short_label: || Ok("Shop".to_owned()),
        summary: || Ok("Do a job".to_owned()),
        icon: "M3 17h18",
    };

    match show_frame(Home, &[broken], "", use_settings()) {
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
        is_common: false,
        label: || Ok("A long name".to_owned()),
        short_label: || Ok("Short".to_owned()),
        summary: || Ok("Do a job".to_owned()),
        icon: "M3 17h18",
    }
}

const MANY_JOBS: &[Job] = &[
    plain_job("drive"),
    plain_job("switch-list"),
    Job {
        is_common: true,
        ..plain_job("dispatch")
    },
    plain_job("yard"),
    Job {
        is_common: true,
        ..plain_job("shop")
    },
];

#[component]
fn PageWithManyJobs(count: usize, fragment: String) -> Element {
    let words = Words::new(TEXT_FILES, &["en-GB".to_owned()])?;
    use_context_provider(|| words);
    let jobs: Vec<_> = MANY_JOBS.iter().take(count).copied().collect();
    let remember = |setting: &str, choice: &str| {
        SAVED.with_borrow_mut(|saved| saved.push(format!("{setting}={choice}")));
    };
    let settings = Settings {
        save: remember,
        ..use_settings()
    };
    show_frame(Home, &jobs, &fragment, settings)
}

thread_local! {
    static SAVED: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

fn bar_at(count: usize, fragment: &str) -> String {
    let page = dioxus_ssr::render_element(rsx! { PageWithManyJobs { count, fragment } });
    let (_, bar) = page.split_once("bottom-bar").unwrap_or_default();
    bar.to_owned()
}

#[test]
fn the_bottom_bar_has_the_common_jobs_and_the_open_job() {
    let cases = [
        ("", ["#home", "#dispatch", "#shop", "#drive"]),
        ("#drive", ["#home", "#dispatch", "#shop", "#drive"]),
        ("#yard", ["#home", "#dispatch", "#shop", "#yard"]),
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
    let bar = bar_at(4, "");
    assert_eq!(links_in(&bar).len(), 5, "{bar}");
    assert!(!bar.contains("<button"), "{bar}");
}

#[component]
fn PageThatLosesAJob() -> Element {
    let mut count = use_signal(|| 5);
    use_effect(move || count.set(4));
    rsx! { PageWithManyJobs { count: count(), fragment: "" } }
}

fn addresses_between(start: &str, end: &str, page: &str) -> Vec<String> {
    let (_, part) = page.split_once(start).unwrap_or_default();
    let (part, _) = part.split_once(end).unwrap_or_default();
    let addresses = part.split("href=\"").skip(1);
    let addresses = addresses.filter_map(|link| link.split_once('"'));
    addresses.map(|(address, _)| address.to_owned()).collect()
}

#[test]
fn the_first_page_has_the_same_jobs_as_the_list_beside_it() {
    let mut page = VirtualDom::new(PageThatLosesAJob);
    page.rebuild_in_place();

    for count in [5, 4] {
        let drawn = dioxus_ssr::render(&page);
        let list = addresses_between(r#"class="jobs""#, "</nav>", &drawn);
        let cards = addresses_between("<main", "</main>", &drawn);
        assert_eq!(cards.len(), count, "{drawn}");
        assert_eq!(list[1..], cards, "{drawn}");

        // The first round draws the list beside the page. The second round
        // draws the cards.
        for _ in 0..2 {
            page.process_events();
            page.render_immediate(&mut NoOpMutations);
        }
    }
}

fn element_that_listens_for(name: &str, changes: &Mutations) -> Option<ElementId> {
    changes.edits.iter().find_map(|change| match change {
        Mutation::NewEventListener { name: event, id } if event == name => Some(*id),
        _ => None,
    })
}

/// Finds the control that has this name in its `data-control` attribute.
fn control(name: &str, changes: &Mutations) -> Option<ElementId> {
    changes.edits.iter().find_map(|change| match change {
        Mutation::SetAttribute {
            name: "data-control",
            value: AttributeValue::Text(text),
            id,
            ..
        } if text == name => Some(*id),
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

fn focus(page: &VirtualDom, id: ElementId) {
    let data = PlatformEventData::new(Box::new(SerializedFocusData::default()));
    send(page, id, "focusin", data);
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
    let button = control("more-jobs", &changes).unwrap();
    let frame = element_that_listens_for("focusin", &changes)
        .expect("The list should close when the keyboard focus moves to the page.");
    let ways_to_close: [&dyn Fn(&VirtualDom); 4] = [
        &|page| click(page, button),
        &|page| click(page, frame),
        &|page| focus(page, frame),
        &|page| press(page, button, Key::Escape),
    ];

    // The bar always has links to Home and three jobs. The open list has links
    // to the other two jobs.
    for close in ways_to_close {
        click(&page, button);
        assert_eq!(count_links_on_bar(&mut page), 6);

        close(&page);
        assert_eq!(count_links_on_bar(&mut page), 4);
    }

    // If a person presses a key other than Escape, the list stays open. A click
    // on the button then closes the list.
    click(&page, button);
    assert_eq!(count_links_on_bar(&mut page), 6);
    press(&page, button, Key::Tab);
    click(&page, button);
    assert_eq!(count_links_on_bar(&mut page), 4);
}

fn open_popups(page: &mut VirtualDom) -> Vec<&'static str> {
    page.render_immediate(&mut NoOpMutations);
    let page = dioxus_ssr::render(page);
    let is_open = |name: &&str| page.contains(&format!(r#" id="{name}""#));
    ["more-jobs", "your-settings"]
        .into_iter()
        .filter(is_open)
        .collect()
}

#[test]
fn only_one_popup_is_open_at_a_time() {
    let (mut page, changes) = page_with_five_jobs();
    let more_jobs = control("more-jobs", &changes).unwrap();
    let settings = control("your-settings", &changes).unwrap();

    for (first, name, second, other) in [
        (more_jobs, "more-jobs", settings, "your-settings"),
        (settings, "your-settings", more_jobs, "more-jobs"),
    ] {
        click(&page, first);
        focus(&page, first);
        assert_eq!(open_popups(&mut page), [name]);

        click(&page, second);
        assert_eq!(open_popups(&mut page), [other]);

        focus(&page, first);
        assert_eq!(open_popups(&mut page), [""; 0]);
    }
}

#[test]
fn the_settings_panel_stays_open_and_saves_each_theme_that_a_person_picks() {
    let (mut page, changes) = page_with_five_jobs();
    click(&page, control("your-settings", &changes).unwrap());
    let panel = page.render_immediate_to_vec();
    assert_eq!(SAVED.take(), [""; 0]);
    let themes = [
        ("dark", "Dark"),
        ("light", "Light"),
        ("contrast", "High contrast"),
        ("auto", "Auto"),
    ];

    for (name, label) in themes {
        let choice = control(&format!("theme-{name}"), &panel).unwrap();
        let form = SerializedFormData::new(String::new(), Vec::new());
        click(&page, choice);
        focus(&page, choice);
        send(
            &page,
            choice,
            "change",
            PlatformEventData::new(Box::new(form)),
        );
        assert_eq!(open_popups(&mut page), ["your-settings"]);
        assert_eq!(SAVED.take(), [format!("theme={name}")]);

        let drawn = dioxus_ssr::render(&page);
        let setting = format!(r#"data-setting="dr-theme={name}""#);
        assert!(drawn.contains(&setting), "{drawn}");
        let (_, picked) = drawn.split_once("checked=true").unwrap_or_default();
        assert!(picked.contains(&format!("theme-{name}")), "{drawn}");
        assert_eq!(drawn.matches("checked=true").count(), 1, "{drawn}");
        assert!(picked.contains(&format!(">{label}</label>")), "{drawn}");
    }

    press(&page, control("theme-auto", &panel).unwrap(), Key::Escape);
    assert_eq!(open_popups(&mut page), [""; 0]);
}

#[test]
fn a_screen_reader_can_tell_if_the_list_of_other_jobs_is_open() {
    let (mut page, changes) = page_with_five_jobs();
    let button = control("more-jobs", &changes).unwrap();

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
    assert_eq!(bar.matches(icon).count(), 5, "{bar}");
}
