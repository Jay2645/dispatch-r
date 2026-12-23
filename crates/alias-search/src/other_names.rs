//! Looks up a name such as "ATSF" and finds "Santa Fe", another name for the
//! same railroad.

use std::collections::{HashMap, HashSet};

use crate::words::words;

/// Holds groups of names. For example, "ATSF" and "Santa Fe" are in one group
/// because they name the same railroad.
#[derive(Debug)]
pub struct OtherNames {
    // Holds the names in each group. Each name is stored twice. The first copy
    // is the text that `compared_form` returns, and the second copy is the name
    // as the caller wrote it.
    groups: Vec<Vec<(String, String)>>,
    // Maps each name to the groups that contain it. The key is the text that
    // `compared_form` returns for the name. The values are indexes into
    // `groups`.
    groups_of_name: HashMap<String, Vec<usize>>,
}

impl OtherNames {
    /// Takes groups such as `[["ATSF", "Santa Fe"], ["SP", "Espee"]]`.
    pub fn new<Group, Name>(groups: impl IntoIterator<Item = Group>) -> Self
    where
        Group: IntoIterator<Item = Name>,
        Name: AsRef<str>,
    {
        let groups: Vec<_> = groups.into_iter().map(compared_group).collect();
        let mut groups_of_name: HashMap<String, Vec<usize>> = HashMap::new();

        for (index, group) in groups.iter().enumerate() {
            for (form, _) in group {
                groups_of_name.entry(form.clone()).or_default().push(index);
            }
        }

        Self {
            groups,
            groups_of_name,
        }
    }

    /// Finds the groups that have `name`, and lists the other names in them
    /// without repeats. Ignores capitals, accents, and most punctuation.
    pub fn of(&self, name: &str) -> Vec<&str> {
        let form = compared_form(name);
        let Some(holders) = self.groups_of_name.get(&form) else {
            return Vec::new();
        };
        let mut seen = HashSet::from([form.as_str()]);
        holders
            .iter()
            .filter_map(|index| self.groups.get(*index))
            .flatten()
            .filter(|(other_form, _)| seen.insert(other_form.as_str()))
            .map(|(_, other)| other.as_str())
            .collect()
    }
}

// Leaves out a name that has no letters or digits.
fn compared_group<Group, Name>(group: Group) -> Vec<(String, String)>
where
    Group: IntoIterator<Item = Name>,
    Name: AsRef<str>,
{
    let names = group
        .into_iter()
        .map(|name| (compared_form(name.as_ref()), name.as_ref().to_owned()));
    names.filter(|(form, _)| !form.is_empty()).collect()
}

// Names match if this function gives the same text for each name.
fn compared_form(name: &str) -> String {
    words(name).join(" ")
}
