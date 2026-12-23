//! Some railroad programs have two lists of locomotives. One list has the
//! equipment records, and the other has the DCC records. This module links an
//! entry in each list if both entries are for the same locomotive. The full
//! rules are in `docs/architecture/0005-inventory.md`, section 5.

use std::collections::HashMap;

use crate::RoadNumber;

/// The road name and number from an equipment record or a DCC record.
#[derive(Debug, Clone, Copy)]
pub struct LocomotiveEntry<'a> {
    /// The road name, such as `ATSF`.
    pub road: &'a str,
    /// The full road number, such as `2650-0042`.
    pub number: &'a str,
    /// The parts of `number`, from [`RoadNumber::read`].
    pub parts: &'a RoadNumber,
}

/// An equipment entry and a DCC entry for the same locomotive.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LocomotiveLink {
    /// The index in the list of equipment entries.
    pub equipment: usize,
    /// The index in the list of DCC entries.
    pub dcc: usize,
}

// An entry with its index in the caller's list.
type Indexed<'a> = (usize, LocomotiveEntry<'a>);

// A road name with a full road number or a base number.
type Key<'a> = (&'a str, &'a str);

// Maps each key to its entry's index, or to `None` if several entries share the
// key.
type ByKey<'a> = HashMap<Key<'a>, Option<usize>>;

/// Links two entries that have the same road name and the same road number. If
/// there is no exact match, `2650-0042` is linked to `2650` instead. An entry
/// with several matches is not linked. The links can come in any order.
pub fn link_locomotives(
    equipment: &[LocomotiveEntry<'_>],
    dcc: &[LocomotiveEntry<'_>],
) -> Vec<LocomotiveLink> {
    let mut equipment = entries_that_can_link(equipment);
    let mut dcc = entries_that_can_link(dcc);
    let equipment_by_number = by_key(&equipment, full_number);
    let dcc_by_number = by_key(&dcc, full_number);
    let mut links = link_single_matches(&equipment_by_number, &dcc_by_number);

    equipment.retain(|(_, entry)| !dcc_by_number.contains_key(&full_number(entry)));
    dcc.retain(|(_, entry)| !equipment_by_number.contains_key(&full_number(entry)));
    links.extend(link_by_base_number(equipment, dcc));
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

// Links `2650` to `2650-0042`. Either one can be the equipment entry.
fn link_by_base_number(equipment: Vec<Indexed<'_>>, dcc: Vec<Indexed<'_>>) -> Vec<LocomotiveLink> {
    let (equipment_with_code_or_copy, equipment_without_code_or_copy) =
        split_by_code_or_copy_number(equipment);
    let (dcc_with_code_or_copy, dcc_without_code_or_copy) = split_by_code_or_copy_number(dcc);

    let mut links = link_single_matches(&equipment_without_code_or_copy, &dcc_with_code_or_copy);
    links.extend(link_single_matches(
        &equipment_with_code_or_copy,
        &dcc_without_code_or_copy,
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

fn link_single_matches(equipment: &ByKey<'_>, dcc: &ByKey<'_>) -> Vec<LocomotiveLink> {
    equipment
        .iter()
        .filter_map(|(key, entry)| {
            Some(LocomotiveLink {
                equipment: (*entry)?,
                dcc: (*dcc.get(key)?)?,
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
