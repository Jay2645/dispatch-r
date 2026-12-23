//! The places where a layout keeps its equipment, such as towns, rooms,
//! shelves, and tracks. A place can contain other places, at any number of
//! levels. The rules are in
//! `docs/architecture/0006-reading-and-saving-a-layout.md`, section 1.

use std::collections::{BTreeMap, HashSet};

/// A place on the layout or in the house around it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Place {
    /// The key that the layout's program gives the place. No two places share
    /// one.
    pub key: String,
    /// The name that a person gave the place.
    pub name: String,
    /// The key of the place that contains this one, or `None` at the top.
    pub inside: Option<String>,
    /// The type of track. The value is `None` if the place is not a track, or
    /// if the program does not give the type.
    pub track_type: Option<TrackType>,
}

/// The main use of a track.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrackType {
    /// A track where an industry loads and unloads cars.
    Spur,
    /// A yard track.
    Yard,
    /// A track where railroads exchange cars.
    Interchange,
    /// A track where trains wait before and after they run.
    Staging,
}

/// Finds places by key, and finds what is around or inside a place.
#[derive(Debug, Clone, Default)]
pub struct PlaceLookup<'a> {
    by_key: BTreeMap<&'a str, &'a Place>,
    contents: BTreeMap<&'a str, Vec<&'a Place>>,
}

impl<'a> PlaceLookup<'a> {
    /// Sorts a layout's places by key. If a key repeats, only the first place
    /// with that key is kept.
    // TODO: The layout's program can save bad data. Report a key that two
    // places share. Also report an `inside` key that does not belong to any
    // place.
    pub fn new(places: &'a [Place]) -> Self {
        let mut sorted = Self::default();

        for place in places {
            if sorted.by_key.contains_key(place.key.as_str()) {
                continue;
            }

            sorted.by_key.insert(&place.key, place);

            if let Some(outer) = &place.inside {
                sorted.contents.entry(outer).or_default().push(place);
            }
        }

        sorted
    }

    /// Finds the place with this key.
    pub fn get(&self, key: &str) -> Option<&'a Place> {
        self.by_key.get(key).copied()
    }

    /// Lists the place with this key and every place around it, starting with
    /// the innermost. The list is empty if no place has the key.
    pub fn path(&self, key: &str) -> Vec<&'a Place> {
        let mut path = Vec::new();
        let mut keys = HashSet::new();
        let mut next = self.get(key);

        while let Some(place) = next {
            // TODO: In bad data, two places can contain each other. Report
            // them.
            if !keys.insert(&place.key) {
                break;
            }

            path.push(place);
            next = self.container(place);
        }

        path
    }

    /// Lists the places directly inside the place with this key.
    pub fn contents(&self, key: &str) -> &[&'a Place] {
        self.contents.get(key).map_or(&[], Vec::as_slice)
    }

    pub(crate) fn iter(&self) -> impl Iterator<Item = &'a Place> {
        self.by_key.values().copied()
    }

    // Every place at the top level is a location. A place inside another place
    // is a track if it has a track type or if nothing is inside it.
    pub(crate) fn is_track(&self, place: &Place) -> bool {
        let is_track = place.track_type.is_some() || self.contents(&place.key).is_empty();
        is_track && self.container(place).is_some()
    }

    fn container(&self, place: &Place) -> Option<&'a Place> {
        self.get(place.inside.as_deref()?)
    }
}
