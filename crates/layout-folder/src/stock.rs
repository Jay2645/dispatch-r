//! What cars and Operations locomotives have in common: the key, the place, the planned
//! move, the clones that stand in for a car on a train, and the clash of two entries with the
//! same key.

use std::collections::HashMap;
use std::fmt;

use crate::document::{Document, ElementId};
use crate::error::Error;
use crate::problem::{Problem, Problems};
use crate::values::{self, OPERATIONS_ROOT};

/// Where a car or locomotive is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Whereabouts {
    /// It has no place.
    Nowhere,
    /// Its place is not known.
    Unknown,
    /// It is at a location, on no track.
    Location {
        /// The location's id.
        location: String,
    },
    /// The places file has no location with the id the file gives. Only
    /// [`Places::resolve`](crate::Places::resolve) says this.
    MissingLocation {
        /// The location's id as the file gives it.
        location: String,
    },
    /// It is on a track.
    Track {
        /// The location's id.
        location: String,
        /// The track's id.
        track: String,
    },
}

/// What a car and an Operations locomotive both have.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stock {
    /// The element in the document.
    pub element: ElementId,
    /// The reporting mark.
    pub road_name: Option<String>,
    /// The number, which some folders extend with a code after a hyphen.
    pub road_number: Option<String>,
    /// The key: the road name and number joined with nothing between them. The id stored in
    /// the file is not used, because it may be stale.
    pub id: String,
    /// Who owns it.
    pub owner: Option<String>,
    /// The free-text comment.
    pub comment: Option<String>,
    /// Where the file says it is. A track that is not one of its location's tracks, or a
    /// location the places file does not have, is for [`Places::resolve`] to settle.
    ///
    /// [`Places::resolve`]: crate::Places::resolve
    pub whereabouts: Whereabouts,
    /// Whether it is out of service.
    pub out_of_service: bool,
    /// The attributes that make it part of a planned move, in the order written. A car
    /// that a clone stands in for also lists `clone`.
    pub planned_move: Vec<String>,
}

/// A clone: a stand-in for a car or locomotive on a train, never an item.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StandIn {
    /// The element in the document.
    pub element: ElementId,
    /// The reporting mark.
    pub road_name: Option<String>,
    /// The number, with the clone suffix.
    pub road_number: Option<String>,
    /// The key of the car it stands in for; none when the number has no clone suffix.
    pub original_id: Option<String>,
    /// Where it stands, which is where the original really is.
    pub whereabouts: Whereabouts,
}

/// Two entries that come to the same key. The first is kept and the other dropped.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IdClash {
    /// The key.
    pub id: String,
    /// The entry that is kept.
    pub kept: ElementId,
    /// The entry that is dropped.
    pub dropped: ElementId,
}

/// Keeps the first of the entries that come to one key: `places` says what is kept for each
/// key (where the entry is in its list, or which element it is). When an earlier entry has
/// `id`, what was kept for it is returned and the entry is to be dropped; otherwise `id` is
/// taken for the entry, keeping `kept` for it.
pub(crate) fn keep_first<T: Copy>(places: &mut HashMap<String, T>, id: &str, kept: T) -> Option<T> {
    if let Some(&earlier) = places.get(id) {
        return Some(earlier);
    }
    places.insert(id.to_string(), kept);
    None
}

/// Where to find an item or a stand-in by key. It is not shown when a list is printed.
#[derive(Clone, PartialEq, Eq, Default)]
struct Index {
    items: HashMap<String, usize>,
    stand_ins: HashMap<String, usize>,
}

impl fmt::Debug for Index {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Index({} items)", self.items.len())
    }
}

/// The items of a file, the stand-ins in it and the clashes found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StockList<T> {
    items: Vec<T>,
    stand_ins: Vec<StandIn>,
    /// The entries dropped because an earlier one has the same key.
    pub clashes: Vec<IdClash>,
    /// The values that could not be read, each in an entry that is still listed.
    pub problems: Vec<Problem>,
    index: Index,
}

impl<T: AsRef<Stock> + AsMut<Stock>> StockList<T> {
    /// Reads every `element_name` element under the `container_name` element of an
    /// Operations file. `make` builds the item from the element and what is common to all.
    /// `problems` holds what the caller found already and collects what is found here.
    pub(crate) fn read(
        doc: &Document,
        container_name: &'static str,
        element_name: &str,
        mut problems: Problems,
        make: impl Fn(&Document, ElementId, Stock, &mut Problems) -> T,
    ) -> Result<Self, Error> {
        let root = values::expect_root(doc, OPERATIONS_ROOT)?;
        let container = values::required_child(doc, root, container_name)?;
        let mut list = Self {
            items: Vec::new(),
            stand_ins: Vec::new(),
            clashes: Vec::new(),
            problems: Vec::new(),
            index: Index::default(),
        };
        for element in doc.children_named(container, element_name) {
            let stock = read_stock(doc, element, &mut problems);
            let is_clone = problems.keep(element, values::flag(doc, element, "clone"));
            if is_clone {
                list.add_stand_in(stock);
                continue;
            }
            list.add_item(make(doc, element, stock, &mut problems));
        }
        list.mark_originals();
        list.problems = problems.into_vec();
        Ok(list)
    }

    fn add_stand_in(&mut self, stock: Stock) {
        let original_id = original_id(&stock);
        if let Some(id) = &original_id {
            let place = self.stand_ins.len();
            self.index.stand_ins.entry(id.clone()).or_insert(place);
        }
        self.stand_ins.push(StandIn {
            element: stock.element,
            road_name: stock.road_name,
            road_number: stock.road_number,
            original_id,
            whereabouts: stock.whereabouts,
        });
    }

    fn add_item(&mut self, item: T) {
        let stock = item.as_ref();
        if let Some(kept) = keep_first(&mut self.index.items, &stock.id, self.items.len()) {
            let kept_element = self.items.get(kept).map(|k| k.as_ref().element);
            self.clashes.extend(kept_element.map(|kept| IdClash {
                id: stock.id.clone(),
                kept,
                dropped: stock.element,
            }));
            return;
        }
        self.items.push(item);
    }

    /// A car that a clone stands in for is in a planned move, whatever else it says.
    fn mark_originals(&mut self) {
        let places: Vec<usize> = self
            .index
            .stand_ins
            .keys()
            .filter_map(|id| self.index.items.get(id).copied())
            .collect();
        for place in places {
            if let Some(item) = self.items.get_mut(place) {
                item.as_mut().planned_move.push("clone".to_string());
            }
        }
    }
}

impl<T> StockList<T> {
    /// The real items, in file order, with a clash's second entry dropped.
    pub fn items(&self) -> &[T] {
        &self.items
    }

    /// The clones, in file order.
    pub fn stand_ins(&self) -> &[StandIn] {
        &self.stand_ins
    }
}

impl<T: AsRef<Stock>> StockList<T> {
    /// The item with this key: the road name and number joined.
    pub fn get(&self, id: &str) -> Option<&T> {
        self.items.get(*self.index.items.get(id)?)
    }

    /// The item a stand-in stands in for.
    pub fn original_of(&self, stand_in: &StandIn) -> Option<&T> {
        self.get(stand_in.original_id.as_deref()?)
    }

    /// Where the item really is: where its stand-in stands if it has one, else where the file
    /// puts it. Run the result through [`Places::resolve`](crate::Places::resolve) for the rule
    /// about a track that is not one of its location's tracks.
    pub fn effective_whereabouts(&self, item: &T) -> Whereabouts {
        let stock = item.as_ref();
        let stand_in = self
            .index
            .stand_ins
            .get(&stock.id)
            .and_then(|place| self.stand_ins.get(*place));
        stand_in.map_or_else(|| stock.whereabouts.clone(), |s| s.whereabouts.clone())
    }
}

/// The attributes that, when set, make a car or locomotive part of a planned move: where it
/// is going, the route and schedule it is on, and the train it is assigned to.
const PLANNED_MOVE: [&str; 12] = [
    "destinationId",
    "secDestinationId",
    "nextDestId",
    "nextDestTrackId",
    "routeLocationId",
    "routeDestinationId",
    "routePath",
    "scheduleId",
    "wait",
    "pickupId",
    "nextLoad",
    "train",
];

/// The prefixes of the attributes for where to return a car empty (`rwe`) or loaded (`rwl`):
/// the destination, its track and the load.
const RETURN_PREFIXES: [&str; 2] = ["rwe", "rwl"];

fn makes_a_planned_move(name: &str) -> bool {
    PLANNED_MOVE.contains(&name)
        || RETURN_PREFIXES
            .iter()
            .any(|prefix| name.starts_with(prefix))
}

fn read_stock(doc: &Document, element: ElementId, problems: &mut Problems) -> Stock {
    let road_name = problems.keep(element, values::text(doc, element, "roadName"));
    let road_number = problems.keep(element, values::text(doc, element, "roadNumber"));
    let id = format!(
        "{}{}",
        road_name.as_deref().unwrap_or_default(),
        road_number.as_deref().unwrap_or_default()
    );
    let planned_move = doc
        .attributes(element)
        .filter(|attribute| makes_a_planned_move(attribute.name) && !attribute.raw.is_empty())
        .map(|attribute| attribute.name.to_string())
        .collect();
    Stock {
        element,
        road_name,
        road_number,
        id,
        owner: problems.keep(element, values::text(doc, element, "owner")),
        comment: problems.keep(element, values::text(doc, element, "comment")),
        whereabouts: read_whereabouts(doc, element, problems),
        out_of_service: problems.keep(element, values::flag(doc, element, "outOfService")),
        planned_move,
    }
}

fn read_whereabouts(doc: &Document, element: ElementId, problems: &mut Problems) -> Whereabouts {
    if problems.keep(element, values::flag(doc, element, "locUnknown")) {
        return Whereabouts::Unknown;
    }
    let Some(location) = problems.keep(element, values::text(doc, element, "locationId")) else {
        return Whereabouts::Nowhere;
    };
    match problems.keep(element, values::text(doc, element, "secLocationId")) {
        Some(track) => Whereabouts::Track { location, track },
        None => Whereabouts::Location { location },
    }
}

const CLONE_MARKER: &str = "-(Clone)";
const CLONE_DIGITS: usize = 4;

/// The key of the car a clone stands in for: its road name and its number before the hyphen,
/// `(Clone)` and at least four digits that end it.
fn original_id(clone: &Stock) -> Option<String> {
    let number = clone.road_number.as_deref()?;
    let (base, digits) = number.rsplit_once(CLONE_MARKER)?;
    let numbered = digits.len() >= CLONE_DIGITS && digits.bytes().all(|b| b.is_ascii_digit());
    numbered.then(|| format!("{}{base}", clone.road_name.as_deref().unwrap_or_default()))
}
