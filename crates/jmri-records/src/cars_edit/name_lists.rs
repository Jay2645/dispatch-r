//! The lists of names that [JMRI](https://www.jmri.org/) offers for cars and
//! locomotives, such as its list of roads. See "Lists of names" in
//! `docs/reference/jmri-inventory-files.md`.

use roxmltree::Node;

use super::value_of;
use crate::edit::{EditError, Edits, NewElement};
use crate::record_file::{RecordFileError, children};

/// Adds new names to JMRI's lists, in JMRI's order. A list never gets one name
/// twice. `root` is the top element of the file named `file`.
pub(crate) fn add_names<E: From<RecordFileError> + From<EditError>>(
    edits: &mut Edits<'_>,
    root: Node<'_, '_>,
    file: &'static str,
    mut names: Vec<(NameList, String)>,
) -> Result<(), E> {
    // If several new names belong at the same spot in a list, they are written
    // in the order of this sort.
    names.sort_by(|(list, name), (other_list, other)| {
        (list, list.order(name)).cmp(&(other_list, list.order(other)))
    });
    names.dedup();

    for (list, name) in names {
        let (list_tag, tag, attribute) = list.tags();
        let missing = RecordFileError::MissingList {
            file,
            element: list_tag,
        };
        let element = children(root, list_tag).next().ok_or(missing)?;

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

/// One of the lists of names that JMRI offers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum NameList {
    Models,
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
            NameList::Models => ("models", "model", "name"),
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
