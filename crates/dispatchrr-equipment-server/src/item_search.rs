//! The server uses this module to search the cars and locomotives for the Find
//! screen. The [alias-search](../../alias-search/README.md) crate compares the
//! typed words with the words of each item.

use alias_search::SearchList;
use dispatchrr_equipment::{InventoryItem, NamedPlace, ShopState};

/// The number of cars and locomotives on one page of the Find screen.
// TODO: Move this constant to `dispatchrr-equipment`. The browser needs the
// number to work out how many pages there are.
pub const ITEMS_PER_PAGE: usize = 20;

/// Holds a layout's cars and locomotives, and searches them. When the layout's
/// files are read again, make a new `ItemSearch`.
#[derive(Debug)]
pub struct ItemSearch {
    items: Vec<InventoryItem>,
    list: SearchList,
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
    /// Gets a layout's cars and locomotives ready to search. The `items`
    /// argument is the list that
    /// [`InventoryRecords::items`](crate::InventoryRecords::items) returns.
    pub fn new(items: Vec<InventoryItem>) -> Self {
        let list = SearchList::new(items.iter().map(searched_texts));
        Self { items, list }
    }

    /// Searches for `query` and returns one page of the items found. The first
    /// page is 1. An empty query finds every item. If `still_to_label` is true,
    /// only items that need a label code are found.
    pub fn find(&self, query: &str, still_to_label: bool, page: usize) -> FoundItems<'_> {
        let positions = self.list.find(query).into_iter();
        let matching = positions.filter_map(|position| self.items.get(position));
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
}

fn searched_texts(item: &InventoryItem) -> Vec<String> {
    // People type "UP4014" to find UP 4014. To make that work, we search the
    // road name and the number as one string.
    //
    // TODO: Search the other names of a railroad too, because people use them.
    // If a person searches for "Santa Fe", the search should find the cars
    // marked ATSF.
    let road_and_number = format!("{} {}", item.road_name, item.full_road_number);
    let mut texts = vec![
        road_and_number,
        item.type_name.clone(),
        item.owner.clone(),
        item.color.clone(),
        // TODO: Leave out the HTML tags that a comment can have. A search for
        // "br" now finds every comment with a line break tag.
        item.comment.clone(),
    ];
    texts.extend(item.label_code.clone());
    // Some programs use the name of a locomotive as the key of its DCC record.
    texts.extend(item.dcc_key().map(str::to_owned));
    texts.extend(place_names(item).map(|place| place.name.clone()));
    texts
}

// If an item is in the shop, its `place` field is `None`. The `shop` field then
// holds the name of the place.
//
// TODO: If a person searches for the name of the repair shop, find every car in
// the shop. A shop can have a separate track for each fault or each stage of
// work. If a car is on one of those tracks, `ShopState` holds only the name of
// the track. A search for the name of the shop does not find that car.
fn place_names(item: &InventoryItem) -> impl Iterator<Item = &NamedPlace> {
    let (place, shop_place) = match &item.shop {
        Some(ShopState::Fault(place) | ShopState::Stage(place)) => (None, Some(place)),
        Some(ShopState::Other(place)) => (Some(place), None),
        None => (item.place.as_ref(), None),
    };

    let place_and_outer = place
        .into_iter()
        .flat_map(|found| [&found.place].into_iter().chain(&found.inside));
    place_and_outer.chain(shop_place)
}
