//! The lists of names that [JMRI](https://www.jmri.org/) offers for a car, such
//! as its list of roads. See "Lists of names" in
//! `docs/reference/jmri-inventory-files.md`.

use roxmltree::Node;

use super::{CarEditError, value_of};
use crate::cars::CAR_FILE;
use crate::edit::{Edits, NewElement};
use crate::record_file::{RecordFileError, children};

/// If a list is missing one of the names, adds the name to the list. The name
/// goes where JMRI would sort it.
pub(super) fn add_names(
    edits: &mut Edits<'_>,
    root: Node<'_, '_>,
    mut names: Vec<(NameList, String)>,
) -> Result<(), CarEditError> {
    // If several new names belong at the same spot in a list, they are written
    // in the order of this sort.
    names.sort_by(|(list, name), (other_list, other)| {
        (list, list.order(name)).cmp(&(other_list, list.order(other)))
    });
    names.dedup();

    for (list, name) in names {
        let (list_tag, tag, attribute) = list.tags();
        let missing = RecordFileError::MissingList {
            file: CAR_FILE.name,
            element: list_tag,
        };
        let element = children(root, list_tag)
            .next()
            .ok_or(CarEditError::File(missing))?;

        if children(element, tag).any(|entry| value_of(entry, attribute) == name) {
            continue;
        }

        let after = children(element, tag)
            .find(|entry| list.order(value_of(*entry, attribute)) > list.order(&name));
        let new = NewElement {
            name: tag,
            attributes: &[(attribute, &name)],
        };

        match after {
            Some(sibling) => edits.insert_before(sibling, &new)?,
            None => edits.append_child(element, &new)?,
        }
    }

    Ok(())
}

/// One of the lists of names that JMRI offers for a car.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum NameList {
    Roads,
    Types,
    Colors,
    Lengths,
    Owners,
}

impl NameList {
    /// The tag names of the list and of an entry, and the name of the entry's
    /// value attribute.
    fn tags(self) -> (&'static str, &'static str, &'static str) {
        match self {
            NameList::Roads => ("roads", "road", "name"),
            NameList::Types => ("types", "type", "name"),
            NameList::Colors => ("colors", "color", "name"),
            NameList::Lengths => ("lengths", "length", "value"),
            NameList::Owners => ("owners", "owner", "name"),
        }
    }

    /// JMRI sorts the list by this key. Lengths sort as numbers.
    fn order(self, value: &str) -> (u64, &str) {
        match self {
            NameList::Lengths => (value.parse().unwrap_or(u64::MAX), value),
            _ => (0, value),
        }
    }
}
