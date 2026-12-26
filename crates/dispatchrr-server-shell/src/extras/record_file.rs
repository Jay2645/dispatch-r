//! Dispatch-R keeps each type of record in a file of its own in `records/`. For
//! example, the cars are in `cars.json`. This code keeps the values of a record
//! and does not use them.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::path::{Path, PathBuf};

use dispatchrr_core::PermanentId;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use super::json_file;
use crate::layout_access::EXTRAS_FOLDER;

/// A record holds everything that Dispatch-R keeps about one thing, such as a
/// car, a place, or a person.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct KeptRecord {
    /// The key that the home program gives the thing. If the home program does
    /// not have the thing, the value is `None`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    /// The values that Dispatch-R last read from the home program or wrote to
    /// it.
    pub last_known: Map<String, Value>,
    /// The facts that only Dispatch-R keeps. The price of a car is one of them.
    pub own: Map<String, Value>,
}

/// The reason that a file of records could not be used.
#[derive(Debug)]
#[non_exhaustive]
pub enum RecordFileError {
    /// The file has more than one record with this ID.
    RepeatedId(PermanentId),
    /// More than one record has this key. In the home program, only one thing
    /// of that type has the key, so at least one of the records is wrong.
    RepeatedKey(String),
    /// The contents could not be read or written as JSON.
    Json(serde_json::Error),
}

// Dispatch-R has to report a repeated ID, so the file holds a list. If the file
// were a JSON object with the IDs as its keys, `serde_json` would keep only the
// last record with that ID.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Entry {
    id: PermanentId,
    record: KeptRecord,
}

#[derive(Serialize)]
struct EntryRef<'a> {
    id: PermanentId,
    record: &'a KeptRecord,
}

/// Returns the path of the file for one type of record inside the layout's
/// folder. For example, the name `cars` gives `dispatch-r/records/cars.json`.
/// The name has to be in the program's code. It cannot come from a request.
pub fn record_file(name: &'static str) -> PathBuf {
    Path::new(EXTRAS_FOLDER)
        .join("records")
        .join(format!("{name}.json"))
}

/// Reads the contents of a file of records.
///
/// # Errors
///
/// Returns [`RecordFileError::RepeatedId`] if two records have the same ID, and
/// [`RecordFileError::RepeatedKey`] if two records have the same key. Returns
/// [`RecordFileError::Json`] if the contents cannot be read.
pub fn read_records(contents: &[u8]) -> Result<BTreeMap<PermanentId, KeptRecord>, RecordFileError> {
    let entries: Vec<Entry> = serde_json::from_slice(contents).map_err(RecordFileError::Json)?;
    let mut records = BTreeMap::new();

    for Entry { id, record } in entries {
        if records.insert(id, record).is_some() {
            return Err(RecordFileError::RepeatedId(id));
        }
    }

    check_keys(&records)?;
    Ok(records)
}

/// Returns the new contents of a file of records.
///
/// # Errors
///
/// Returns [`RecordFileError::RepeatedKey`] if two records have the same key,
/// because [`read_records`] could not read the file again. Returns
/// [`RecordFileError::Json`] if the JSON cannot be written.
pub fn write_records(
    records: &BTreeMap<PermanentId, KeptRecord>,
) -> Result<Vec<u8>, RecordFileError> {
    check_keys(records)?;

    let entries: Vec<_> = records
        .iter()
        .map(|(id, record)| EntryRef { id: *id, record })
        .collect();
    json_file(&entries).map_err(RecordFileError::Json)
}

fn check_keys(records: &BTreeMap<PermanentId, KeptRecord>) -> Result<(), RecordFileError> {
    let mut keys = BTreeSet::new();
    let repeated = records
        .values()
        .filter_map(|record| record.key.as_deref())
        .find(|key| !keys.insert(*key));

    match repeated {
        Some(key) => Err(RecordFileError::RepeatedKey(key.to_owned())),
        None => Ok(()),
    }
}

impl fmt::Display for RecordFileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::RepeatedId(id) => write!(f, "two records have the ID {id}"),
            Self::RepeatedKey(key) => write!(f, "two records have the key {key}"),
            Self::Json(error) => write!(f, "the records could not be read or written: {error}"),
        }
    }
}

impl std::error::Error for RecordFileError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::RepeatedId(_) | Self::RepeatedKey(_) => None,
            Self::Json(error) => Some(error),
        }
    }
}
