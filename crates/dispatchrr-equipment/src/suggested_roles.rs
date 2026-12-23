//! Suggests roles for locations and tracks. A person then confirms or changes
//! each suggestion. The suggestions come from names and track types. The roles
//! are in `docs/architecture/0005-inventory.md`, section 1.

use std::collections::BTreeMap;

use crate::matching_words::{MatchingWords, split_words};
use crate::{Place, PlaceLookup, Role, TrackType};

/// Suggests roles for places. The map lists each suggested role under the key
/// of its place. If the value is `None`, ask a person for the role. If a place
/// is not in the map, use the role of the place around it.
pub fn suggest_roles(
    places: &PlaceLookup<'_>,
    words: &MatchingWords,
) -> BTreeMap<String, Option<Role>> {
    let (tracks, locations): (Vec<_>, Vec<_>) =
        places.iter().partition(|place| is_track(place, places));
    let mut suggested = BTreeMap::new();

    for location in locations {
        let role = suggest_location_role(location, &tracks_at(location, places), words);
        suggested.insert(location.key.clone(), role);
    }

    let track_roles = tracks.into_iter().filter_map(|track| {
        let role = suggest_track_role(track, places, &suggested, words)?;
        Some((track.key.clone(), Some(role)))
    });
    let track_roles: Vec<_> = track_roles.collect();
    suggested.extend(track_roles);
    suggested
}

// A place inside another place is a track if it has a track type or contains no
// other places. Every other place is a location.
fn is_track(place: &Place, places: &PlaceLookup<'_>) -> bool {
    let is_track = place.track_type.is_some() || places.contents(&place.key).is_empty();
    is_track && places.container(place).is_some()
}

fn tracks_at<'a>(location: &'a Place, places: &PlaceLookup<'a>) -> Vec<&'a Place> {
    let contents = places.contents(&location.key).iter().copied();
    contents.filter(|place| is_track(place, places)).collect()
}

// A track that contains other places never gets the role `Fault` or `Stage`.
fn suggest_track_role(
    track: &Place,
    places: &PlaceLookup<'_>,
    locations: &BTreeMap<String, Option<Role>>,
    words: &MatchingWords,
) -> Option<Role> {
    let role = if is_in_shop(track, places, locations) {
        suggest_shop_track_role(track, words)?
    } else {
        suggest_other_track_role(track, words)?
    };

    let is_repair_role = matches!(role, Role::Fault | Role::Stage);
    let is_empty = places.contents(&track.key).is_empty();
    (is_empty || !is_repair_role).then_some(role)
}

// Checks the locations around the track, starting with the innermost. The first
// location with a suggested role gives the answer. The search also ends at a
// location that could be a town. A town in a workshop is still part of the
// layout.
fn is_in_shop(
    track: &Place,
    places: &PlaceLookup<'_>,
    locations: &BTreeMap<String, Option<Role>>,
) -> bool {
    for place in places.path(&track.key) {
        let Some(role) = locations.get(&place.key) else {
            continue;
        };

        let mut tracks = tracks_at(place, places).into_iter();

        if role.is_some() || tracks.any(|track| track.track_type.is_some()) {
            return *role == Some(Role::Shop);
        }
    }

    false
}

// Looks at the location's name first. A location called `Blue tote` is probably
// not part of the layout, even if it has a yard track.
fn suggest_location_role(
    location: &Place,
    tracks: &[&Place],
    words: &MatchingWords,
) -> Option<Role> {
    // A track at the top level counts as a location. A person has to choose its
    // role. A track called `Storage A` could belong to an industry on the
    // layout.
    if location.track_type.is_some() {
        return None;
    }

    let name = &location.name;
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

fn are_all_storage(tracks: &[&Place], words: &MatchingWords) -> bool {
    tracks.iter().all(|track| is_yard_or_unknown(track)) && are_all_named_storage(tracks, words)
}

fn are_all_named_storage(tracks: &[&Place], words: &MatchingWords) -> bool {
    let is_named_storage = |track: &&Place| has_word(&track.name, &words.storage);
    !tracks.is_empty() && tracks.iter().all(is_named_storage)
}

// A town on the layout can have a repair track and other tracks. If a location
// has only repair tracks, it is probably a workshop for models.
fn are_on_layout(tracks: &[&Place], words: &MatchingWords) -> bool {
    let other_uses = [words.storage.as_slice(), &words.fault, &words.stage].concat();
    let mut names = tracks
        .iter()
        .filter(|track| is_yard_or_unknown(track))
        .map(|track| &track.name);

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

fn has_train_track(tracks: &[&Place]) -> bool {
    let train_types = [Some(TrackType::Interchange), Some(TrackType::Staging)];
    tracks
        .iter()
        .any(|track| train_types.contains(&track.track_type))
}

// Spurs, interchange tracks, and staging tracks are often named for an industry
// or a town, such as `Broken Bow`.
fn is_yard_or_unknown(track: &Place) -> bool {
    matches!(track.track_type, Some(TrackType::Yard) | None)
}

fn suggest_shop_track_role(track: &Place, words: &MatchingWords) -> Option<Role> {
    let is_storage = has_word(&track.name, &words.storage);

    match (
        has_word(&track.name, &words.fault),
        has_word(&track.name, &words.stage),
    ) {
        (true, true) => None,
        (true, false) => Some(Role::Fault),
        (false, true) => Some(Role::Stage),
        (false, false) => is_storage.then_some(Role::Storage),
    }
}

fn suggest_other_track_role(track: &Place, words: &MatchingWords) -> Option<Role> {
    if !is_yard_or_unknown(track) {
        return None;
    }

    match (
        has_word(&track.name, &words.shop),
        has_word(&track.name, &words.fault),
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
