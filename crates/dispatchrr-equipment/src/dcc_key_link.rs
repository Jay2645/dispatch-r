//! In some railroad programs, the equipment record of a car or locomotive names
//! its DCC record. This module links those records. The rules are in
//! `docs/architecture/0006-reading-and-saving-a-layout.md`, section 1.

use std::collections::{BTreeMap, HashSet};

use crate::{LinkEntry, RecordLink};

/// The result of linking equipment entries to DCC entries.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RecordLinks {
    /// Each pair is an equipment entry and a DCC entry for one car or
    /// locomotive. The pairs can be in any order.
    pub pairs: Vec<RecordLink>,
    /// The indexes of the equipment entries whose DCC record could not be read
    /// this time.
    pub unread: Vec<usize>,
    // Several equipment entries name the same DCC record. A person has to
    // choose the right car or locomotive.
    pub(crate) disputed_equipment: Vec<usize>,
    pub(crate) disputed_dcc: Vec<usize>,
}

impl RecordLinks {
    // If an equipment entry has a DCC entry, or if its DCC record could not be
    // read, we do not look for a match by road number.
    pub(crate) fn settled_equipment(&self) -> HashSet<usize> {
        let paired = self.pairs.iter().map(|pair| pair.equipment);
        paired.chain(self.unread.iter().copied()).collect()
    }

    pub(crate) fn settled_dcc(&self) -> HashSet<usize> {
        self.pairs.iter().map(|pair| pair.dcc).collect()
    }
}

pub(crate) fn link_by_dcc_key(
    equipment: &[LinkEntry<'_>],
    dcc: &[LinkEntry<'_>],
    dcc_was_read: bool,
) -> RecordLinks {
    let dcc = indexes_by_key(dcc);
    let mut links = RecordLinks::default();

    for (key, equipment) in indexes_by_key(equipment) {
        let dcc = dcc.get(key).and_then(|indexes| indexes.first()).copied();

        match (equipment.as_slice(), dcc) {
            // Someone deleted the DCC record that this equipment record names.
            // If this is a locomotive, we look for another DCC record with its
            // road number.
            (_, None) if dcc_was_read => {}
            (equipment, None) => links.unread.extend(equipment),
            (&[equipment], Some(dcc)) => links.pairs.push(RecordLink { equipment, dcc }),
            _ => {
                links.disputed_equipment.extend(equipment);
                links.disputed_dcc.extend(dcc);
            }
        }
    }

    links
}

fn indexes_by_key<'a>(entries: &[LinkEntry<'a>]) -> BTreeMap<&'a str, Vec<usize>> {
    let mut indexes: BTreeMap<_, Vec<_>> = BTreeMap::new();

    for (index, entry) in entries.iter().enumerate() {
        if let Some(key) = entry.dcc_key {
            indexes.entry(key).or_default().push(index);
        }
    }

    indexes
}
