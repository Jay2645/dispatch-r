//! This module searches the cars and locomotives for the Find screen. The
//! [alias-search](../../alias-search/README.md) crate compares the typed words
//! with the words of each item. The `railroad-names` crate lists the marks and
//! names of real railroads, such as "ATSF" and "Santa Fe".

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::sync::OnceLock;

use alias_search::{OtherNames, SearchList, words};
use dispatchrr_equipment::{CommonType, InventoryItem, NamedPlace, ShopState};
use railroad_names::spellings;

use crate::inventory_search::ITEMS_PER_PAGE;

/// Holds a layout's cars and locomotives, and searches them. If the cars or
/// locomotives change, make a new `ItemSearch`.
#[derive(Debug)]
pub struct ItemSearch {
    items: Vec<InventoryItem>,
    layout_railroads: Vec<Vec<String>>,
    type_names: HashMap<CommonType, String>,
    // `prepare` builds this search list, or the first search with a query does.
    // The work takes a while for the largest layouts. To show every item, a
    // screen does not need the search list.
    list: OnceLock<SearchList>,
}

/// One page of the cars and locomotives that a search finds.
#[derive(Debug)]
pub struct FoundItems<'a> {
    /// The items on this page. A search for `box` lists an item with the word
    /// `box` before an item with `boxcar`.
    pub items: Vec<&'a InventoryItem>,
    /// The number of items that match. One page shows at most
    /// [`ITEMS_PER_PAGE`] of them.
    pub total: usize,
    /// The number of the page that `items` holds. If the caller asks for a page
    /// past the end of the list, the search returns the last page.
    pub page: usize,
}

impl ItemSearch {
    /// Takes a layout's cars and locomotives. Each group in `layout_railroads`
    /// lists the names of one railroad.
    ///
    /// TODO: Let a person add their own railroads. A layout can have a made-up
    /// railroad, and the built-in list does not have it. No part of Dispatch-R
    /// saves a person's railroads yet.
    pub fn new(items: Vec<InventoryItem>, layout_railroads: &[Vec<String>]) -> Self {
        Self {
            items,
            layout_railroads: layout_railroads.to_vec(),
            type_names: HashMap::new(),
            list: OnceLock::new(),
        }
    }

    /// Lets a search find an item by the name of its type in the person's
    /// language. If a type is named `Coal Hopper`, a search for "coal" finds
    /// the cars of that type.
    #[must_use]
    pub fn with_type_names(self, type_names: HashMap<CommonType, String>) -> Self {
        Self { type_names, ..self }
    }

    /// Builds the search list. For the largest layouts, this can take a second.
    /// If the caller never calls this function, the first search with a query
    /// builds the search list.
    pub fn prepare(&self) {
        self.list();
    }

    /// Returns true if the layout has no cars and no locomotives.
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    /// Returns how many items on the whole layout need a label code.
    pub fn still_to_label(&self) -> usize {
        let items = self.items.iter();
        items.filter(|item| item.needs_label_code).count()
    }

    /// Searches for `query` and returns one page of the items found. The first
    /// page is 1. An empty query finds every item. If `still_to_label` is true,
    /// only items that need a label code are found.
    pub fn find(&self, query: &str, still_to_label: bool, page: usize) -> FoundItems<'_> {
        let positions = if words(query).is_empty() {
            (0..self.items.len()).collect()
        } else {
            self.list().find(query)
        };

        let matching = positions
            .into_iter()
            .filter_map(|position| self.items.get(position));
        let found: Vec<_> = matching
            .filter(|item| item.needs_label_code || !still_to_label)
            .collect();
        let last_page = found.len().div_ceil(ITEMS_PER_PAGE).max(1);
        let page = page.clamp(1, last_page);
        let before_page = (page - 1) * ITEMS_PER_PAGE;
        let on_page = found.iter().skip(before_page).take(ITEMS_PER_PAGE);
        FoundItems {
            items: on_page.copied().collect(),
            total: found.len(),
            page,
        }
    }

    fn list(&self) -> &SearchList {
        self.list
            .get_or_init(|| search_list(&self.items, &self.layout_railroads, &self.type_names))
    }
}

// Returns two lists of railroad names. The first list is built in. The second
// list comes from the layout. Each group in it holds the names of one railroad.
// If a name in a layout's group is a built-in name of a railroad, the group
// also gets that railroad's other built-in names. For example, a layout can
// list "Warbonnet" and "Santa Fe" in one group. A search for "Warbonnet" then
// finds the cars marked ATSF.
fn name_lists(layout_railroads: &[Vec<String>]) -> [OtherNames; 2] {
    let built_in = OtherNames::new(railroad_names::groups());
    let layout = OtherNames::new(layout_railroads.iter().map(|group| {
        let listed = group.iter().flat_map(|name| built_in.of(name));
        let own = group.iter().map(String::as_str);
        own.chain(listed).collect::<Vec<_>>()
    }));
    [built_in, layout]
}

// Holds each name that a person can type for the road of a car or locomotive.
struct RoadTexts {
    // Holds the road as it is written in the record, with "&" and with "and".
    // It also holds the road's one-word names, such as "Espee". The search puts
    // the item's number after each of these names. A search for "UP4014" then
    // finds the item marked UP 4014.
    numbered: BTreeSet<String>,
    // Holds the names of two words or more, such as "Union Pacific Railroad".
    // The search reads each name as a text of its own, so "UnionPacific" finds
    // it too.
    longer: Vec<String>,
}

impl RoadTexts {
    fn new(road: &str, railroads: &Railroads) -> Self {
        let own = BTreeSet::from(spellings(road));
        // Holds the names that a layout lists together with this road.
        let added: HashSet<&str> = own
            .iter()
            .flat_map(|spelling| railroads.layout.of(spelling))
            .collect();
        let listed = own
            .iter()
            .flat_map(|spelling| {
                railroads
                    .name_lists
                    .iter()
                    .flat_map(|list| list.of(spelling))
            })
            .filter(|name| added.contains(name) || !railroads.is_company_mark(name, road))
            .flat_map(spellings);
        let (longer, one_word): (BTreeSet<_>, BTreeSet<_>) =
            listed.partition(|name| name.contains(' '));
        let mut numbered = own;
        numbered.extend(one_word);
        Self {
            numbered,
            longer: without_repeats(longer),
        }
    }
}

// Holds the names and the reporting marks of railroads. They are the same for
// every item, so they are made once.
struct Railroads {
    name_lists: [OtherNames; 2],
    // Holds the layout's groups of names as the layout wrote them.
    layout: OtherNames,
    // Holds the reporting marks of each railroad that has more than one.
    companies: Vec<Vec<&'static str>>,
}

impl Railroads {
    fn new(layout_railroads: &[Vec<String>]) -> Self {
        Self {
            name_lists: name_lists(layout_railroads),
            layout: OtherNames::new(layout_railroads),
            companies: railroad_names::reporting_marks()
                .filter(|marks| marks.len() > 1)
                .collect(),
        }
    }

    // Some companies have more than one reporting mark. For example, TBOX and
    // RBOX cars belong to one company. A search for "RBOX" must not find a TBOX
    // car, because the two marks are on different cars. This function returns
    // true if the road and the name are both marks of one company. A record can
    // hold a mark in small letters, so the case of the road is ignored.
    fn is_company_mark(&self, name: &str, road: &str) -> bool {
        self.companies.iter().any(|marks| {
            marks.contains(&name) && marks.iter().any(|mark| mark.eq_ignore_ascii_case(road))
        })
    }
}

// A short text is faster to search, so a name is left out if a longer name has
// all its words in the same order. For example, "Union Pacific Railroad" has
// the words of "Union Pacific".
fn without_repeats(names: BTreeSet<String>) -> Vec<String> {
    let mut longest_first: Vec<_> = names
        .into_iter()
        .map(|name| (spaced_words(&name), name))
        .collect();
    longest_first.sort_by_key(|(words, _)| Reverse(words.len()));
    let mut kept: Vec<(String, String)> = Vec::new();

    for (words, name) in longest_first {
        if !kept.iter().any(|(longer, _)| longer.contains(&words)) {
            kept.push((words, name));
        }
    }

    kept.into_iter().map(|(_, name)| name).collect()
}

// Returns the words of a name as the search reads them, with a space around
// each word.
fn spaced_words(name: &str) -> String {
    format!(" {} ", alias_search::words(name).join(" "))
}

// If several items have the same road, the road's names are looked up once.
fn search_list(
    items: &[InventoryItem],
    layout_railroads: &[Vec<String>],
    type_names: &HashMap<CommonType, String>,
) -> SearchList {
    let railroads = Railroads::new(layout_railroads);
    let mut roads = BTreeMap::new();
    SearchList::new(items.iter().map(|item| {
        let road = roads
            .entry(item.details.common.road_name.as_str())
            .or_insert_with(|| RoadTexts::new(&item.details.common.road_name, &railroads));
        let common_type = item.details.common_type;
        let type_name = common_type.and_then(|common_type| type_names.get(&common_type));
        let mut texts = searched_texts(item, road);
        texts.extend(type_name.cloned());
        texts
    }))
}

fn searched_texts(item: &InventoryItem, road: &RoadTexts) -> Vec<String> {
    let names = road.numbered.iter();
    let mut texts: Vec<_> = names
        .map(|name| format!("{name} {}", item.details.common.full_road_number))
        .collect();
    texts.extend([
        item.details.type_name.clone(),
        item.details.common.model.clone(),
        item.details.common.owner.clone(),
        item.details.color.clone(),
        // TODO: Leave out the HTML tags that a comment can have. A search for
        // "br" now finds every comment with a line break tag.
        item.details.common.comment.clone(),
    ]);
    texts.extend(road.longer.iter().cloned());
    texts.extend(item.label_code.clone());
    // Some programs use the name of a locomotive as the key of its DCC record.
    texts.extend(item.dcc_key().map(str::to_owned));
    texts.extend(place_names(item).map(|place| place.name.clone()));
    texts
}

// If an item is in the shop, the `shop` field has the shop track and every
// place around the track. Each name in the `place` field is one of these names.
fn place_names(item: &InventoryItem) -> impl Iterator<Item = &NamedPlace> {
    let place = match &item.shop {
        Some(ShopState::Fault(place) | ShopState::Stage(place) | ShopState::Other(place)) => {
            Some(place)
        }
        None => item.place.as_ref(),
    };

    place
        .into_iter()
        .flat_map(|found| [&found.place].into_iter().chain(&found.inside))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_search_with_words_builds_the_search_list() {
        let search = ItemSearch::new(Vec::new(), &[]);
        search.find("", false, 1);
        search.find(" - ", false, 1);
        assert!(search.list.get().is_none());

        search.find("boxcar", false, 1);
        assert!(search.list.get().is_some());
    }

    #[test]
    fn prepare_builds_the_search_list() {
        let search = ItemSearch::new(Vec::new(), &[]);
        search.prepare();
        let found = search.list.get().map(|list| list.find("boxcar"));
        assert_eq!(found, Some(Vec::new()));
    }
}
