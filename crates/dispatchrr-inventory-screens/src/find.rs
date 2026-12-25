//! Draws the Find screen. A person can search for a road name, a road number,
//! or the code on a label. The screen then lists the cars and locomotives that
//! match.

use std::time::Duration;

use dioxus::core::Task;
use dioxus::prelude::*;
use dispatchrr_core::{FluentArgs, MessageError};
use dispatchrr_inventory::{ITEMS_PER_PAGE, InventoryResults, InventorySearch};
use dispatchrr_web_shell::browser::show_from_top;
use dispatchrr_web_shell::words::{message, message_with};
use futures_timer::Delay;

use crate::EquipmentList;
use crate::page_buttons::PageButtons;
use crate::search_form::SearchForm;

/// A search that the Find screen asks for.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SearchRequest {
    /// The screen counts its requests, and the first request is number 1. The
    /// results from before any request are number 0.
    pub number: usize,
    /// What the person searches for.
    pub search: InventorySearch,
}

impl SearchRequest {
    fn next(&self, search: InventorySearch) -> Self {
        Self {
            number: self.number.wrapping_add(1),
            search,
        }
    }
}

// The list changes when a person stops typing for this long. If the list
// changed after every letter, the rows would flicker while the person types.
//
// TODO: If version 0.8 of the crate dioxus-sdk-time
// (https://crates.io/crates/dioxus-sdk-time) is out, use its function
// `use_debounce` for this pause. Version 0.7.0 turns on the default features of
// Dioxus (https://dioxuslabs.com/), and the web page leaves those features out.
const TYPING_PAUSE: Duration = Duration::from_millis(250);

/// Draws the Find screen. It passes each new search to `on_search`, and the
/// rows of the list turn gray. If `results` comes back with the `number` of the
/// newest request, the rows are no longer gray.
///
/// TODO: If the server could not read part of the layout, show which part. The
/// list can be out of date, and a person needs to know that.
///
/// TODO: If the server is slow to answer a search, or the search fails, tell
/// the person. Until the answer comes, the old rows stay on the screen in gray.
///
/// TODO: If the search box is empty, show the person's recent items above the
/// list. Show the items that belong to the person there too. See UI-38 in
/// docs/requirements/screens.md.
#[component]
pub fn Find(
    results: InventoryResults,
    number: usize,
    on_search: EventHandler<SearchRequest>,
) -> Element {
    // If a person types or clicks a button, the screen saves the new request in
    // this signal. If the person types faster than the server answers,
    // `results` still has the matches for an earlier request.
    let mut wanted = use_signal(|| SearchRequest {
        number,
        search: results.search.clone(),
    });

    // These are the results on the screen, and the number of the request that
    // they answer. The screen takes one answer for each request. If it took
    // more, the rows could move while a person reaches for one.
    let mut shown = use_hook(|| CopyValue::new((number, results.clone())));
    let wanted_number = wanted.read().number;

    if number == wanted_number && shown.peek().0 != wanted_number {
        shown.set((number, results));
    }

    let (shown_number, results) = shown.read().clone();
    let is_old = shown_number != wanted_number;
    let mut waiting = use_signal(|| None::<Task>);
    let title = message("inventory-find-title")?;

    let search_after_typing = move |text| {
        let search = InventorySearch {
            text,
            page: 1,
            ..wanted().search
        };
        wanted.set(wanted().next(search));
        let search = spawn(async move {
            Delay::new(TYPING_PAUSE).await;
            on_search.call(wanted());
        });

        if let Some(earlier) = waiting.replace(Some(search)) {
            earlier.cancel();
        }
    };
    let mut search_now = move |search| {
        if let Some(earlier) = waiting.take() {
            earlier.cancel();
        }

        wanted.set(wanted().next(search));
        on_search.call(wanted());
    };
    let switch_still_to_label = move |still_to_label| {
        search_now(InventorySearch {
            still_to_label,
            page: 1,
            ..wanted().search
        });
    };
    let listed = results.search.clone();
    let open_page = move |page| {
        // `page` is the number of the page that the person asks for. The person
        // picks it from the list on the screen. If that list is from an earlier
        // search, the new search shows its page 1.
        let search = wanted().search;
        let is_same_search = InventorySearch {
            page: listed.page,
            ..search.clone()
        } == listed;
        let page = if is_same_search { page } else { 1 };
        search_now(InventorySearch { page, ..search });

        // The page buttons are below the list. If a person clicks a page
        // button, the screen scrolls to the top of the list. The rows of the
        // new page appear there when the answer comes.
        show_from_top(".equipment-list");
    };

    rsx! {
        document::Title { {title} }
        SearchForm {
            text: wanted.read().search.text.clone(),
            only_unlabeled: wanted.read().search.still_to_label,
            still_to_label: results.still_to_label,
            on_type: search_after_typing,
            on_switch: switch_still_to_label,
        }
        Results { results, is_old, on_page: open_page }
    }
}

// `is_old` is true while the list waits for the results of a new search. The
// rows are gray during that time.
//
// TODO: The rows have no buttons or links yet. If you add one, turn it off
// while the row is gray, so that nobody presses it just before the row changes.
#[component]
fn Results(results: InventoryResults, is_old: bool, on_page: EventHandler<usize>) -> Element {
    let status = describe(&results)?;
    let InventoryResults {
        search,
        items,
        total,
        ..
    } = results;
    let has_filter = !search.text.trim().is_empty() || search.still_to_label;

    // If a search has more matches than fit on one page, the screen shows the
    // number of matches. If the number changes, a screen reader announces it.
    let status_class = match total {
        0 => "nothing-found",
        _ if has_filter && total > ITEMS_PER_PAGE => "matches",
        _ => "hidden-text",
    };

    rsx! {
        p { role: "status", class: status_class, "data-announce": "", {status} }

        if total > 0 {
            div { class: "results", "data-stale": is_old, aria_busy: is_old,
                EquipmentList { items }
            }
            PageButtons { page: search.page, total, on_page }
        }
    }
}

fn describe(results: &InventoryResults) -> Result<String, MessageError> {
    let text = results.search.text.trim();
    let mut args = FluentArgs::new();
    args.set("count", results.total);
    args.set("text", text);

    match (results.total, results.search.still_to_label) {
        (1.., _) => message_with("inventory-matches", &args),
        (0, true) if text.is_empty() => message("inventory-nothing-to-label"),
        (0, true) => message_with("inventory-nothing-to-label-matches", &args),
        (0, false) if text.is_empty() => message("inventory-no-items"),
        (0, false) => message_with("inventory-nothing-matches", &args),
    }
}
