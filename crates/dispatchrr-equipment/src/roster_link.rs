//! [JMRI](https://www.jmri.org/) lists locomotives in two places: Operations
//! and the roster. This module links an engine in Operations to a roster entry
//! if they are the same locomotive. The full rules are in
//! `docs/architecture/0005-inventory.md`, section 5.

use std::collections::HashMap;

use crate::RoadNumber;

/// The road name and number of an engine or roster entry.
#[derive(Debug, Clone, Copy)]
pub struct LocomotiveEntry<'a> {
    /// The road name, such as `ATSF`.
    pub road: &'a str,
    /// The full road number, such as `2650-0042`.
    pub number: &'a str,
    /// The parts of `number`, from [`RoadNumber::read`].
    pub parts: &'a RoadNumber,
}

/// An engine and a roster entry for the same locomotive.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RosterLink {
    /// The engine's index in the list of engines.
    pub engine: usize,
    /// The roster entry's index in the list of roster entries.
    pub roster_entry: usize,
}

// An entry with its index in the caller's list.
type Indexed<'a> = (usize, LocomotiveEntry<'a>);

// A road name with a full road number or a base number.
type Key<'a> = (&'a str, &'a str);

// Maps each key to its entry's index, or to `None` if several entries share the
// key.
type ByKey<'a> = HashMap<Key<'a>, Option<usize>>;

/// Links engines to roster entries with the same road name and road number. If
/// there is no exact match, `2650-0042` is linked to `2650` instead. An entry
/// with several matches is not linked. The links can come in any order.
pub fn link_engines_to_roster(
    engines: &[LocomotiveEntry<'_>],
    roster: &[LocomotiveEntry<'_>],
) -> Vec<RosterLink> {
    let mut engines = entries_that_can_link(engines);
    let mut roster = entries_that_can_link(roster);
    let engines_by_number = by_key(&engines, full_number);
    let roster_by_number = by_key(&roster, full_number);
    let mut links = link_single_matches(&engines_by_number, &roster_by_number);

    engines.retain(|(_, engine)| !roster_by_number.contains_key(&full_number(engine)));
    roster.retain(|(_, entry)| !engines_by_number.contains_key(&full_number(entry)));
    links.extend(link_by_base_number(engines, roster));
    links
}

// Leaves out entries with no road name, road number, or base number.
fn entries_that_can_link<'a>(entries: &[LocomotiveEntry<'a>]) -> Vec<Indexed<'a>> {
    entries
        .iter()
        .copied()
        .enumerate()
        .filter(|(_, entry)| !entry.road.is_empty() && !entry.parts.base.is_empty())
        .collect()
}

// Links `2650` to `2650-0042`. Either one can be the engine.
fn link_by_base_number(engines: Vec<Indexed<'_>>, roster: Vec<Indexed<'_>>) -> Vec<RosterLink> {
    let (engines_with_code_or_copy, engines_without_code_or_copy) =
        split_by_code_or_copy_number(engines);
    let (roster_with_code_or_copy, roster_without_code_or_copy) =
        split_by_code_or_copy_number(roster);

    let mut links = link_single_matches(&engines_without_code_or_copy, &roster_with_code_or_copy);
    links.extend(link_single_matches(
        &engines_with_code_or_copy,
        &roster_without_code_or_copy,
    ));
    links
}

fn split_by_code_or_copy_number(entries: Vec<Indexed<'_>>) -> (ByKey<'_>, ByKey<'_>) {
    let (with, without): (Vec<_>, Vec<_>) = entries
        .into_iter()
        .partition(|(_, entry)| has_code_or_copy_number(entry));
    (by_key(&with, base_number), by_key(&without, base_number))
}

pub(crate) fn has_code_or_copy_number(entry: &LocomotiveEntry<'_>) -> bool {
    entry.parts.code.is_some() || entry.parts.copy_number.is_some()
}

fn link_single_matches(engines: &ByKey<'_>, roster: &ByKey<'_>) -> Vec<RosterLink> {
    engines
        .iter()
        .filter_map(|(key, engine)| {
            Some(RosterLink {
                engine: (*engine)?,
                roster_entry: (*roster.get(key)?)?,
            })
        })
        .collect()
}

fn by_key<'a>(entries: &[Indexed<'a>], key: fn(&LocomotiveEntry<'a>) -> Key<'a>) -> ByKey<'a> {
    let mut found = HashMap::new();

    for (index, entry) in entries {
        found
            .entry(key(entry))
            .and_modify(|only| *only = None)
            .or_insert(Some(*index));
    }

    found
}

fn full_number<'a>(entry: &LocomotiveEntry<'a>) -> Key<'a> {
    (entry.road, entry.number)
}

fn base_number<'a>(entry: &LocomotiveEntry<'a>) -> Key<'a> {
    (entry.road, &entry.parts.base)
}
