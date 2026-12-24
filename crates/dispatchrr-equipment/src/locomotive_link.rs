//! Some railroad programs have two lists of locomotives. One list has the
//! equipment records, and the other has the DCC records. The same locomotive
//! can be in both lists. This module finds its two entries and links them. The
//! full rules are in `docs/architecture/0005-inventory.md`, section 5.
//!
//! A car can also have a DCC record. We link a car only by its DCC key and
//! never by its road number.

use std::collections::{HashMap, HashSet};

use crate::dcc_key_link::link_by_dcc_key;
use crate::{RecordLinks, RoadNumber};

/// The road name and number from an equipment record or a DCC record.
#[derive(Debug, Clone, Copy)]
pub struct LinkEntry<'a> {
    /// The road name, such as `ATSF`.
    pub road: &'a str,
    /// The full road number, such as `2650-0042`.
    pub number: &'a str,
    /// The parts of `number`, from [`RoadNumber::read`].
    pub parts: &'a RoadNumber,
    /// The key of the DCC record. An equipment entry has `None` if its record
    /// does not name a DCC record.
    pub dcc_key: Option<&'a str>,
    /// True for the equipment record of a car.
    pub is_car: bool,
}

/// An equipment entry and a DCC entry for the same car or locomotive.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RecordLink {
    /// The index in the list of equipment entries.
    pub equipment: usize,
    /// The index in the list of DCC entries.
    pub dcc: usize,
}

// An entry with its index in the caller's list.
type Indexed<'a> = (usize, LinkEntry<'a>);

// A road name with a full road number or a base number.
type Key<'a> = (&'a str, &'a str);

// Maps each key to its entry's index, or to `None` if several entries share the
// key.
type ByKey<'a> = HashMap<Key<'a>, Option<usize>>;

/// Links entries by DCC key. Then links the other locomotives by road name and
/// number. Set `dcc_was_read` to `false` if the DCC records could not be read
/// this time. `dcc` can then hold the records from an earlier read.
pub fn link_records(
    equipment: &[LinkEntry<'_>],
    dcc: &[LinkEntry<'_>],
    dcc_was_read: bool,
) -> RecordLinks {
    let mut links = link_by_dcc_key(equipment, dcc, dcc_was_read);
    // We check the DCC keys first. The road number check then skips every entry
    // that is already linked. It also skips an entry if its DCC record could
    // not be read, or if several equipment entries name the same DCC record.
    let mut skipped_equipment = links.settled_equipment();
    skipped_equipment.extend(&links.disputed_equipment);
    let mut skipped_dcc = links.settled_dcc();
    skipped_dcc.extend(&links.disputed_dcc);
    let mut equipment = entries_that_can_link(equipment, &skipped_equipment);
    let mut dcc = entries_that_can_link(dcc, &skipped_dcc);
    let equipment_by_number = by_key(&equipment, full_number);
    let dcc_by_number = by_key(&dcc, full_number);
    let by_number = link_single_matches(&equipment_by_number, &dcc_by_number);
    links.pairs.extend(by_number);

    equipment.retain(|(_, entry)| !dcc_by_number.contains_key(&full_number(entry)));
    dcc.retain(|(_, entry)| !equipment_by_number.contains_key(&full_number(entry)));
    links.pairs.extend(link_by_base_number(equipment, dcc));
    links
}

// Returns the entries that have a road name, a road number, and a base number.
// Skips cars and the entries in `settled`.
fn entries_that_can_link<'a>(
    entries: &[LinkEntry<'a>],
    settled: &HashSet<usize>,
) -> Vec<Indexed<'a>> {
    entries
        .iter()
        .copied()
        .enumerate()
        .filter(|(index, _)| !settled.contains(index))
        .filter(|(_, entry)| !entry.is_car)
        .filter(|(_, entry)| !entry.road.is_empty() && !entry.parts.base.is_empty())
        .collect()
}

// Links `2650` to `2650-0042`. Either one can be the equipment entry.
fn link_by_base_number(equipment: Vec<Indexed<'_>>, dcc: Vec<Indexed<'_>>) -> Vec<RecordLink> {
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

pub(crate) fn has_code_or_copy_number(entry: &LinkEntry<'_>) -> bool {
    entry.parts.code.is_some() || entry.parts.copy_number.is_some()
}

fn link_single_matches(equipment: &ByKey<'_>, dcc: &ByKey<'_>) -> Vec<RecordLink> {
    equipment
        .iter()
        .filter_map(|(key, entry)| {
            Some(RecordLink {
                equipment: (*entry)?,
                dcc: (*dcc.get(key)?)?,
            })
        })
        .collect()
}

fn by_key<'a>(entries: &[Indexed<'a>], key: fn(&LinkEntry<'a>) -> Key<'a>) -> ByKey<'a> {
    let mut found = HashMap::new();

    for (index, entry) in entries {
        found
            .entry(key(entry))
            .and_modify(|only| *only = None)
            .or_insert(Some(*index));
    }

    found
}

fn full_number<'a>(entry: &LinkEntry<'a>) -> Key<'a> {
    (entry.road, entry.number)
}

fn base_number<'a>(entry: &LinkEntry<'a>) -> Key<'a> {
    (entry.road, &entry.parts.base)
}
