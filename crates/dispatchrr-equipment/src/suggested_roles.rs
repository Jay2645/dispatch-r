//! Suggests a role for each location and track in
//! [JMRI](https://www.jmri.org/). A person then confirms or changes each one.
//! The suggestions come from names and track types. The roles are in
//! `docs/architecture/0005-inventory.md`, section 1.

use std::collections::BTreeMap;

use crate::Role;
use crate::role_words::{FAULT_WORDS, NEUTRAL_WORDS, SHOP_WORDS, STORAGE_WORDS, WORK_WORDS};

/// A location in JMRI.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocationEntry<'a> {
    /// JMRI's ID for the location.
    pub id: &'a str,
    /// The name shown in JMRI.
    pub name: &'a str,
    /// The tracks at this location.
    pub tracks: Vec<TrackEntry<'a>>,
}

/// A track at a JMRI location.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TrackEntry<'a> {
    /// JMRI's ID for the track.
    pub id: &'a str,
    /// The name shown in JMRI.
    pub name: &'a str,
    /// The track type, or `None` if it is not known.
    pub track_type: Option<TrackType>,
}

/// The type a track has in JMRI.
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

/// Roles that nobody has confirmed yet. A location or track with no suggestion
/// is left out. Copy a role into `LayoutSettings` only after a person confirms
/// it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SuggestedRoles {
    /// The suggestions for locations. The key is JMRI's location ID.
    pub locations: BTreeMap<String, Role>,
    /// The suggestions for tracks. Most tracks have the same role as their
    /// location. This map holds the ones with a different role. The key is
    /// JMRI's track ID.
    pub tracks: BTreeMap<String, Role>,
}

/// Suggests roles from the names and track types in JMRI.
pub fn suggest_roles(locations: &[LocationEntry<'_>]) -> SuggestedRoles {
    let mut suggested = SuggestedRoles::default();

    for location in locations {
        let location_role = suggest_role_from_name(location.name)
            .or_else(|| suggest_role_from_tracks(&location.tracks));

        if let Some(role) = location_role {
            suggested.locations.insert(location.id.to_owned(), role);
        }

        for track in &location.tracks {
            let track_role = if location_role == Some(Role::Shop) {
                suggest_shop_track_role(track)
            } else {
                suggest_other_track_role(track)
            };

            if let Some(role) = track_role {
                suggested.tracks.insert(track.id.to_owned(), role);
            }
        }
    }

    suggested
}

// Suggests a role only when every word in the name is in the lists in
// `role_words.rs`. An industry called `Acme Storage` gets no suggestion because
// `Acme` is not in the lists.
fn suggest_role_from_name(name: &str) -> Option<Role> {
    let role = find_one_role(
        name,
        [(Role::Shop, SHOP_WORDS), (Role::Storage, STORAGE_WORDS)],
    )?;
    has_only_known_words(name).then_some(role)
}

fn suggest_role_from_tracks(tracks: &[TrackEntry<'_>]) -> Option<Role> {
    if are_all_storage(tracks) {
        return Some(Role::Storage);
    }

    are_for_trains(tracks).then_some(Role::Layout)
}

fn are_all_storage(tracks: &[TrackEntry<'_>]) -> bool {
    let is_storage =
        |track: &TrackEntry<'_>| !is_spur(track) && has_word(track.name, STORAGE_WORDS);
    !tracks.is_empty() && tracks.iter().all(is_storage)
}

fn are_for_trains(tracks: &[TrackEntry<'_>]) -> bool {
    let other_uses = [STORAGE_WORDS, FAULT_WORDS].concat();
    let tracks: Vec<_> = tracks.iter().filter(|track| !is_spur(track)).collect();

    if tracks.iter().any(|track| has_word(track.name, &other_uses)) {
        return false;
    }

    tracks.iter().any(|track| track.track_type.is_some())
}

fn suggest_shop_track_role(track: &TrackEntry<'_>) -> Option<Role> {
    find_one_role(
        track.name,
        [(Role::Fault, FAULT_WORDS), (Role::Stage, WORK_WORDS)],
    )
}

// An industry can have a spur called `Shop`, so spurs get no suggestion here.
fn suggest_other_track_role(track: &TrackEntry<'_>) -> Option<Role> {
    if is_spur(track) {
        return None;
    }

    find_one_role(
        track.name,
        [(Role::Shop, SHOP_WORDS), (Role::Fault, FAULT_WORDS)],
    )
}

fn is_spur(track: &TrackEntry<'_>) -> bool {
    track.track_type == Some(TrackType::Spur)
}

// A name such as `Shop storage` fits two roles, so it gets no suggestion.
fn find_one_role(name: &str, roles: [(Role, &[&str]); 2]) -> Option<Role> {
    let [(first, first_words), (second, second_words)] = roles;

    match (has_word(name, first_words), has_word(name, second_words)) {
        (true, false) => Some(first),
        (false, true) => Some(second),
        _ => None,
    }
}

// Matches whole words only. The name `Boxford` does not match the word `box`.
fn has_word(name: &str, words: &[&str]) -> bool {
    let name = format!(" {} ", split_words(name).join(" "));
    words.iter().any(|word| name.contains(&format!(" {word} ")))
}

// `Shelf B` and `Box A1` count too, although `B` and `A1` are not in the lists.
fn has_only_known_words(name: &str) -> bool {
    let lists = [SHOP_WORDS, STORAGE_WORDS, NEUTRAL_WORDS].concat();
    let known_words = split_words(&lists.join(" "));
    let is_known = |word: &String| known_words.contains(word);
    let is_letter_or_number =
        |word: &String| word.chars().count() == 1 || word.contains(char::is_numeric);

    split_words(name)
        .iter()
        .all(|word| is_known(word) || is_letter_or_number(word))
}

fn split_words(name: &str) -> Vec<String> {
    name.to_lowercase()
        .split(|letter: char| !letter.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .map(str::to_owned)
        .collect()
}
