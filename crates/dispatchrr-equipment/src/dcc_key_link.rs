//! In some railroad programs, a locomotive's equipment record names its DCC
//! record. This module links those records. The rules are in
//! `docs/architecture/0006-reading-and-saving-a-layout.md`, section 1.

use std::collections::{BTreeMap, HashSet};

use crate::{LocomotiveEntry, LocomotiveLink};

/// The result of linking equipment entries to DCC entries.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LocomotiveLinks {
    /// Each pair is an equipment entry and a DCC entry for one locomotive. The
    /// pairs can be in any order.
    pub pairs: Vec<LocomotiveLink>,
    /// The indexes of the equipment entries that name a missing DCC entry. The
    /// entry is missing because the DCC records could not be read this time.
    pub unread: Vec<usize>,
    // Several equipment entries name the same DCC record. A person has to
    // choose the right one.
    pub(crate) disputed_equipment: Vec<usize>,
    pub(crate) disputed_dcc: Vec<usize>,
}

impl LocomotiveLinks {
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
    equipment: &[LocomotiveEntry<'_>],
    dcc: &[LocomotiveEntry<'_>],
    dcc_was_read: bool,
) -> LocomotiveLinks {
    let dcc = indexes_by_key(dcc);
    let mut links = LocomotiveLinks::default();

    for (key, equipment) in indexes_by_key(equipment) {
        let dcc = dcc.get(key).and_then(|indexes| indexes.first()).copied();

        match (equipment.as_slice(), dcc) {
            // Someone deleted the DCC record. We compare the road numbers
            // instead.
            (_, None) if dcc_was_read => {}
            (equipment, None) => links.unread.extend(equipment),
            (&[equipment], Some(dcc)) => links.pairs.push(LocomotiveLink { equipment, dcc }),
            _ => {
                links.disputed_equipment.extend(equipment);
                links.disputed_dcc.extend(dcc);
            }
        }
    }

    links
}

fn indexes_by_key<'a>(entries: &[LocomotiveEntry<'a>]) -> BTreeMap<&'a str, Vec<usize>> {
    let mut indexes: BTreeMap<_, Vec<_>> = BTreeMap::new();

    for (index, entry) in entries.iter().enumerate() {
        if let Some(key) = entry.dcc_key {
            indexes.entry(key).or_default().push(index);
        }
    }

    indexes
}
