//! The change log. The folder `changes/` has one file for each day, and each
//! line of a file is one saved request in JSON.

use std::fmt;
use std::path::{Path, PathBuf};

use dispatchrr_core::{PermanentId, RequestStamp};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use time::{OffsetDateTime, UtcOffset};

use super::layout_file::SaveMark;
use crate::layout_access::EXTRAS_FOLDER;

/// A request whose changes were saved.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LoggedRequest {
    /// The time of the save.
    #[serde(with = "time::serde::rfc3339")]
    pub saved_at: OffsetDateTime,
    /// The save also wrote this mark in `layout.json`.
    pub save_mark: SaveMark,
    /// The ID and the fingerprint of the request. Dispatch-R uses them to
    /// recognize a request that is sent again.
    pub request: RequestStamp,
    /// Who sent the request.
    pub sender: LoggedSender,
    /// The changes in the order that the request lists them.
    pub changes: Vec<LoggedChange>,
}

/// The sender of a saved request.
///
/// TODO: add shared computers and API tokens. They can also change a layout.
/// The log will keep a fingerprint for each of them. The layout's folder must
/// hold nothing about the install. For a shared computer, the log also has to
/// keep the name that the person gave, marked as not verified. See section 1 of
/// `docs/architecture/0001-architecture-outline.md` for the rule.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum LoggedSender {
    /// The ID of a person who has a record in the layout.
    Person(PermanentId),
}

/// One of the changes in a request. See section 2 of
/// `docs/architecture/0012-the-public-interface.md` for the fields.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LoggedChange {
    /// The name of the change, such as `equipment/change-item`.
    #[serde(rename = "type")]
    pub kind: String,
    /// The ID of the changed thing.
    pub record: PermanentId,
    /// The old values. If the change added something, there are none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub was: Option<Value>,
    /// The new values. If the change deleted something, there are none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub now: Option<Value>,
}

/// The reason that the change log could not be read or written.
#[derive(Debug)]
#[non_exhaustive]
pub enum ChangeLogError {
    /// The number of the line that could not be read. Line numbers start at 1.
    Unreadable(usize, serde_json::Error),
    /// The request could not be written as JSON.
    Unwritable(serde_json::Error),
    /// The time of the save has no date in UTC. The `time` crate has no dates
    /// after December 31, 9999.
    NoSuchDay(OffsetDateTime),
}

impl LoggedRequest {
    /// Returns the path of the log file for the day of the save. A day starts
    /// at midnight UTC on every computer.
    ///
    /// # Errors
    ///
    /// Returns [`ChangeLogError::NoSuchDay`] if the time has no date in UTC.
    pub fn log_file(&self) -> Result<PathBuf, ChangeLogError> {
        let in_utc = self
            .saved_at
            .checked_to_offset(UtcOffset::UTC)
            .ok_or(ChangeLogError::NoSuchDay(self.saved_at))?;
        let day = in_utc.date();
        Ok(Path::new(EXTRAS_FOLDER)
            .join("changes")
            .join(format!("{day}.jsonl")))
    }

    /// Returns the new contents of a log file. `old` holds the contents before
    /// the save. If this is the first save of the day, `old` is `None`.
    ///
    /// # Errors
    ///
    /// Returns [`ChangeLogError::Unwritable`] if the JSON cannot be written.
    pub fn add_to(&self, old: Option<&[u8]>) -> Result<Vec<u8>, ChangeLogError> {
        let mut contents = old.unwrap_or_default().to_vec();

        // A person can edit the file and leave out the last line break.
        if contents.last().is_some_and(|last| *last != b'\n') {
            contents.push(b'\n');
        }

        serde_json::to_writer(&mut contents, self).map_err(ChangeLogError::Unwritable)?;
        contents.push(b'\n');
        Ok(contents)
    }
}

/// Returns the requests in the same order as in the log file.
///
/// # Errors
///
/// Returns [`ChangeLogError::Unreadable`] for the first line that cannot be
/// read.
pub fn read_log(contents: &[u8]) -> Result<Vec<LoggedRequest>, ChangeLogError> {
    contents
        .split(|byte| *byte == b'\n')
        .enumerate()
        .filter(|(_, line)| !line.trim_ascii().is_empty())
        .map(|(index, line)| {
            serde_json::from_slice(line)
                .map_err(|error| ChangeLogError::Unreadable(index + 1, error))
        })
        .collect()
}

impl fmt::Display for ChangeLogError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unreadable(line, error) => {
                write!(
                    f,
                    "line {line} of the change log could not be read: {error}"
                )
            }
            Self::Unwritable(error) => {
                write!(f, "the change log could not be written: {error}")
            }
            Self::NoSuchDay(time) => write!(f, "the time {time} has no date in UTC"),
        }
    }
}

impl std::error::Error for ChangeLogError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Unreadable(_, error) | Self::Unwritable(error) => Some(error),
            Self::NoSuchDay(_) => None,
        }
    }
}
