//! Suggests roles for locations and tracks. A person then confirms or changes
//! each suggestion. The suggestions come from names and track types. The roles
//! are in `docs/architecture/0005-inventory.md`, section 1.

use std::collections::BTreeMap;

use crate::Role;
use crate::matching_words::{MatchingWords, split_words};

/// A location, such as a town, a yard, or a room with shelves.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocationEntry<'a> {
    /// The ID that the layout's program gives the location.
    pub id: &'a str,
    /// The name that a person gave the location.
    pub name: &'a str,
    /// The tracks at this location.
    pub tracks: Vec<TrackEntry<'a>>,
}

/// A track at a location.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TrackEntry<'a> {
    /// The ID that the layout's program gives the track.
    pub id: &'a str,
    /// The name that a person gave the track.
    pub name: &'a str,
    /// The track type, or `None` if it is not known.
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

/// Suggests roles for locations and tracks. The map lists each suggested role
/// under the ID of its location or track. If a track is not in the map, use the
/// role of its location.
pub fn suggest_roles(
    locations: &[LocationEntry<'_>],
    words: &MatchingWords,
) -> BTreeMap<String, Role> {
    let mut suggested = BTreeMap::new();

    for location in locations {
        let location_role = suggest_location_role(location, words);

        if let Some(role) = location_role {
            suggested.insert(location.id.to_owned(), role);
        }

        for track in &location.tracks {
            let track_role = if location_role == Some(Role::Shop) {
                suggest_shop_track_role(track, words)
            } else {
                suggest_other_track_role(track, words)
            };

            if let Some(role) = track_role {
                suggested.insert(track.id.to_owned(), role);
            }
        }
    }

    suggested
}

// Looks at the location's name first. A location called `Blue tote` is probably
// not part of the layout, even if it has a yard track.
fn suggest_location_role(location: &LocationEntry<'_>, words: &MatchingWords) -> Option<Role> {
    let LocationEntry { name, tracks, .. } = location;
    let is_named_shop = has_word(name, &words.shop);
    let is_named_storage = has_word(name, &words.storage);
    // A location called `RIP track` could be on the layout if trains use any of
    // its tracks.
    let can_trust_name = has_only_known_words(name, words) && !has_train_track(tracks);

    match (is_named_shop, is_named_storage) {
        (true, true) => None,
        (true, false) => {
            let is_shop = can_trust_name && !are_all_named_storage(tracks, words);
            is_shop.then_some(Role::Shop)
        }
        (false, true) => {
            let is_storage = can_trust_name || are_all_storage(tracks, words);
            is_storage.then_some(Role::Storage)
        }
        (false, false) if are_all_storage(tracks, words) => Some(Role::Storage),
        // A location called `Basement` is probably a room with shelves.
        (false, false) if can_trust_name => None,
        (false, false) => are_on_layout(tracks, words).then_some(Role::Layout),
    }
}

fn are_all_storage(tracks: &[TrackEntry<'_>], words: &MatchingWords) -> bool {
    tracks.iter().all(is_yard_or_unknown) && are_all_named_storage(tracks, words)
}

fn are_all_named_storage(tracks: &[TrackEntry<'_>], words: &MatchingWords) -> bool {
    let is_named_storage = |track: &TrackEntry<'_>| has_word(track.name, &words.storage);
    !tracks.is_empty() && tracks.iter().all(is_named_storage)
}

// A town on the layout can have a repair track and other tracks. If a location
// has only repair tracks, it is probably a workshop for models.
fn are_on_layout(tracks: &[TrackEntry<'_>], words: &MatchingWords) -> bool {
    let other_uses = [words.storage.as_slice(), &words.fault, &words.stage].concat();
    let mut names = tracks
        .iter()
        .filter(|track| is_yard_or_unknown(track))
        .map(|track| track.name);

    if names.clone().any(|name| has_word(name, &other_uses)) {
        return false;
    }

    if has_train_track(tracks) {
        return true;
    }

    let has_yard_track = tracks
        .iter()
        .any(|track| track.track_type == Some(TrackType::Yard));
    has_yard_track && !names.all(|name| has_word(name, &words.shop))
}

fn has_train_track(tracks: &[TrackEntry<'_>]) -> bool {
    let train_types = [Some(TrackType::Interchange), Some(TrackType::Staging)];
    tracks
        .iter()
        .any(|track| train_types.contains(&track.track_type))
}

// Spurs, interchange tracks, and staging tracks are often named for an industry
// or a town, such as `Broken Bow`.
fn is_yard_or_unknown(track: &TrackEntry<'_>) -> bool {
    matches!(track.track_type, Some(TrackType::Yard) | None)
}

fn suggest_shop_track_role(track: &TrackEntry<'_>, words: &MatchingWords) -> Option<Role> {
    let is_storage = has_word(track.name, &words.storage);

    match (
        has_word(track.name, &words.fault),
        has_word(track.name, &words.stage),
    ) {
        (true, true) => None,
        (true, false) => Some(Role::Fault),
        (false, true) => Some(Role::Stage),
        (false, false) => is_storage.then_some(Role::Storage),
    }
}

fn suggest_other_track_role(track: &TrackEntry<'_>, words: &MatchingWords) -> Option<Role> {
    if !is_yard_or_unknown(track) {
        return None;
    }

    match (
        has_word(track.name, &words.shop),
        has_word(track.name, &words.fault),
    ) {
        (true, false) => Some(Role::Shop),
        (false, true) => Some(Role::Fault),
        _ => None,
    }
}

// Matches whole words only. The name `Boxford` does not match the word `box`.
fn has_word(name: &str, words: &[String]) -> bool {
    let name = format!(" {} ", split_words(name).join(" "));
    words.iter().any(|word| name.contains(&format!(" {word} ")))
}

// `Acme Storage` could be an industry on the layout, and `C&O Shops` could be
// where a railroad repairs its engines. `Shelf B` and `Box A1` are clearly
// places to store models.
fn has_only_known_words(name: &str, words: &MatchingWords) -> bool {
    let lists = [words.shop.as_slice(), &words.storage, &words.neutral].concat();
    let known_words = split_words(&lists.join(" "));
    let mut other_words = split_words(name);
    other_words.retain(|word| !known_words.contains(word) && !word.contains(char::is_numeric));

    match other_words.as_slice() {
        [] => true,
        [word] => word.chars().count() == 1,
        _ => false,
    }
}
